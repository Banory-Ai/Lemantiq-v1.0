//! src/index.rs
//! Remplacement : on lit un flux JSONL (Docling) au lieu de parcourir
//! les fichiers et de faire un découpage « bête ».

use anyhow::Result;
use std::fs;
use std::path::Path;
use std::io::BufReader;

use crate::embed::embed;
use crate::embedding::Embedding;

/// Nettoie le préfixe \\?\ des chemins Windows étendus
/// Transforme "\\?\C:\Users\..." en "C:\Users\..."
pub fn clean_windows_path(path: &str) -> String {
    let p = if path.starts_with(r"\\?\") {
        &path[4..]
    } else {
        path
    };
    p.replace("\\", "/").to_lowercase()
}

/// ---------- Module local : lecture JSONL ----------
mod segment {
    use serde::Deserialize;
    use std::io::BufRead;

    #[derive(Debug, Deserialize)]
    pub struct Segment {
        pub path: String,
        pub page: u32,
        #[serde(rename = "type")]
        pub kind: String,
        pub text: String,
    }

    pub fn read_segments<R: BufRead>(reader: R) -> impl Iterator<Item = Segment> {
        reader.lines()
            .filter_map(|l| l.ok())
            .filter_map(|l| {
                match serde_json::from_str(&l) {
                    Ok(seg) => Some(seg),
                    Err(e) => {
                        eprintln!("❌ JSON parsing error: {} - Line: {}", e, &l[..l.len().min(100)]);
                        None
                    }
                }
            })
    }
}

/// ---------- Extraction Docling → JSONL ----------
/// On lit le fichier jsonl produit par : python tools/extract.py pdf/ > pdf-segments.jsonl
pub fn build_index(jsonl_path: &Path, out: &Path) -> Result<()> {
    let storage = crate::storage::LanceStorage::new(out)?;
    
    let mut b_docs = Vec::new();
    let mut b_chunks = Vec::new();
    let mut b_vecs = Vec::new();

    // 1. Ouvre le fichier JSONL
    let file = fs::File::open(jsonl_path)?;
    eprintln!("📁 JSONL path : {}", jsonl_path.display());

    // 2. Lecture réelle pour l’indexation
    let segments = segment::read_segments(BufReader::new(file));
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();

    let mut total_chunks = 0;
    for seg in segments {
        let cleaned = seg.text.trim().to_string();
        if cleaned.len() < 10 {
            continue;
        }

        let sub_chunks = crate::smart_chunk::smart_chunk(
            &seg.path, 
            &cleaned, 
            &empty_set, 
            &chunk_opts
        );

        for sub in sub_chunks {
            if sub.text.len() < 10 { continue; }

            // IMPORTANT (E5 Optimisation) : Le modèle Multilingual-E5 nécessite un préfixe 
            // pour fonctionner à 100% de sa précision.
            let passage_text = format!("passage: {}", &sub.text);
            let embedding = embed(&passage_text)?;
            
            b_docs.push(sub.path);
            b_chunks.push(sub.text.clone());
            b_vecs.push(embedding.to_vec());
            total_chunks += 1;

            if b_docs.len() >= 500 {
                storage.insert_batch(b_docs.clone(), b_chunks.clone(), b_vecs.clone())?;
                b_docs.clear();
                b_chunks.clear();
                b_vecs.clear();
                
                use std::io::Write;
                print!("\r⏳ Processed {} chunks...", total_chunks);
                std::io::stdout().flush().ok();
            }
        }
    }
    
    // Final batch
    if !b_docs.is_empty() {
        storage.insert_batch(b_docs, b_chunks, b_vecs)?;
    }
    
    println!(); 
    println!("✅ Index built in {}: {} total chunks", out.display(), total_chunks);
    Ok(())
}

/// ---------- Vérification rapide ----------
pub fn check_index(path: &Path) -> Result<String> {
    let storage = crate::storage::LanceStorage::new(path)?;
    let count = storage.count_rows()?;
    Ok(format!("{} chunks (LanceDB)", count))
}

/// ---------- Export CSV des chunks d’un fichier ----------
pub fn export_file_chunks(_pattern: &str, _index_path: &Path, _csv_path: &Path) -> Result<()> {
    // Note: cette fonction doit maintenant utiliser un scan LanceDB
    // Ce n'est pas critique pour le fonctionnement de base mais utile pour le debug.
    println!("⚠️ CSV export not yet ported to LanceDB (directory format expected).");
    Ok(())
}

/// ---------- Gestion Delta (Insert Incremental) ----------
/// ---------- Gestion Delta (Insert Incremental) ----------
#[derive(serde::Serialize, serde::Deserialize)]
pub enum DeltaEntry {
    Insert {
        doc: String,
        chunk: String,
        vec: Embedding,
    },
    Delete {
        doc: String,
    },
}

pub fn append_delta(index_path: &Path, entry: &DeltaEntry) -> Result<()> {
    let storage = crate::storage::LanceStorage::new(index_path)?;
    match entry {
        DeltaEntry::Insert { doc, chunk, vec } => {
            let vectors = vec![vec.to_f32().to_vec()];
            // Note: LanceDB vector search performs better without duplicates.
            storage.insert_batch(vec![doc.clone()], vec![chunk.clone()], vectors)?;
        }
        DeltaEntry::Delete { doc } => {
            storage.delete_doc(doc)?;
        }
    }
    Ok(())
}

/// ---------- Import PDF unique (Extraction mémoire) ----------
pub fn import_pdf(pdf_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::pdf_extract::PdfExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = PdfExtractor::new()?;
    let extraction = extractor.extract(pdf_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&extraction.path);
    
    let mut entries = Vec::new();
    
    for seg in extraction.segments {
        let cleaned = seg.text.trim().to_string();
        if cleaned.len() < 10 { continue; }
        
        let sub_chunks = crate::smart_chunk::smart_chunk(
            &path_str,
            &cleaned,
            &empty_set,
            &chunk_opts
        );
        
        for sub in sub_chunks {
            if sub.text.len() < 10 { continue; }
            
            let passage_text = format!("passage: {}", &sub.text);
            let embedding = embed(&passage_text)?;
            let embedding_i8 = Embedding::from_f32(&embedding);
            
            entries.push(DeltaEntry::Insert {
                doc: sub.path,
                chunk: sub.text,
                vec: embedding_i8,
            });
        }
    }
    
    Ok(entries)
}

/// ---------- Import DOCX (Extraction mémoire) ----------
pub fn import_docx(docx_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::docx_extract::DocxExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = DocxExtractor::new()?;
    let text = extractor.extract(docx_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&docx_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    
    Ok(entries)
}

/// ---------- Import XLSX (Extraction mémoire) ----------
pub fn import_xlsx(xlsx_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::xlsx_extract::XlsxExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = XlsxExtractor::new()?;
    let text = extractor.extract(xlsx_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&xlsx_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    
    Ok(entries)
}

/// ---------- Import TXT (Extraction mémoire) ----------
pub fn import_txt(txt_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let text = std::fs::read_to_string(txt_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    // Ensure we store CLEAN path in index
    let path_str = clean_windows_path(&txt_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    
    Ok(entries)
}

/// ---------- Import PPTX (Extraction mémoire) ----------
pub fn import_pptx(pptx_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::pptx_extract::PptxExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = PptxExtractor::new()?;
    let text = extractor.extract(pptx_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    let path_str = clean_windows_path(&pptx_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    Ok(entries)
}

/// ---------- Import Markdown (Extraction mémoire) ----------
pub fn import_md(md_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::md_extract::MarkdownExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = MarkdownExtractor::new()?;
    let text = extractor.extract(md_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    let path_str = clean_windows_path(&md_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    Ok(entries)
}

/// ---------- Import CSV (Extraction mémoire) ----------
pub fn import_csv(csv_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::csv_extract::CsvExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = CsvExtractor::new()?;
    let text = extractor.extract(csv_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    let path_str = clean_windows_path(&csv_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    Ok(entries)
}

/// ---------- Import HTML (Extraction mémoire) ----------
pub fn import_html(html_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::html_extract::HtmlExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = HtmlExtractor::new()?;
    let text = extractor.extract(html_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    let path_str = clean_windows_path(&html_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    Ok(entries)
}

/// ---------- Import Email (Extraction mémoire) ----------
pub fn import_email(email_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::email_extract::EmailExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = EmailExtractor::new()?;
    let text = extractor.extract(email_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    let path_str = clean_windows_path(&email_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    Ok(entries)
}

/// ---------- Import Data (Extraction mémoire) ----------
pub fn import_data(data_path: &Path) -> Result<Vec<DeltaEntry>> {
    use crate::data_extract::DataExtractor;
    use crate::embed::embed;
    use crate::embedding::Embedding;

    let extractor = DataExtractor::new()?;
    let text = extractor.extract(data_path)?;
    
    let chunk_opts = crate::smart_chunk::SmartOptions::default();
    let empty_set = std::collections::HashSet::new();
    
    let path_str = clean_windows_path(&data_path.to_string_lossy());
    let chunks = crate::smart_chunk::smart_chunk(&path_str, &text, &empty_set, &chunk_opts);
    
    let mut entries = Vec::new();
    
    for chunk in chunks {
        if chunk.text.len() < 10 { continue; }
        let passage_text = format!("passage: {}", &chunk.text);
        let embedding = embed(&passage_text)?;
        let embedding_i8 = Embedding::from_f32(&embedding);
        entries.push(DeltaEntry::Insert {
            doc: chunk.path,
            chunk: chunk.text,
            vec: embedding_i8,
        });
    }
    Ok(entries)
}

/// ---------- Synchronisation de dossier ----------
pub fn sync_directories(config: &crate::config::AppConfig) -> Result<(usize, usize, usize)> {
    use walkdir::WalkDir;
    use std::collections::HashSet;

    let index_path = Path::new(&config.index_folder);
    let mut added_files = 0;
    let mut skipped_files = 0;
    let mut deleted_files = 0;

    // 1. Charger l'index existant pour savoir ce qu'on a déjà
    let existing_docs: HashSet<String> = if index_path.exists() {
        if let Ok(storage) = crate::storage::LanceStorage::new(index_path) {
            storage.get_all_docs().unwrap_or_default()
        } else {
            HashSet::new()
        }
    } else {
        HashSet::new()
    };

    let mut found_files_in_all_dirs = HashSet::new();
    let mut to_add = Vec::new();
    let mut all_dir_scopes = Vec::new();

    let max_size_bytes = (config.max_file_size_mb as u64) * 1024 * 1024;
    
    for folder in &config.docs_folders {
        let dir_path = Path::new(folder);
        if !dir_path.exists() { 
            println!("⚠️ Folder does not exist: {}", folder);
            continue; 
        }

        println!("🔄 Synchronizing directory: {}", dir_path.display());

        let abs_dir = std::fs::canonicalize(dir_path).unwrap_or(dir_path.to_path_buf());
        let dir_scope = clean_windows_path(&abs_dir.to_string_lossy());
        all_dir_scopes.push(dir_scope);

        let mut files_checked_in_this_folder = 0;
        for entry in WalkDir::new(dir_path).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            
            if !path.is_file() {
                continue;
            }
            files_checked_in_this_folder += 1;

            // Vérifier la taille
            if let Ok(metadata) = path.metadata() {
                if metadata.len() > max_size_bytes {
                    println!("⏭️ Skipping too large file: {}", path.display());
                    continue; // Skip file if too large
                }
            }

            // Normaliser le chemin pour la comparaison
            let abs_path = std::fs::canonicalize(path).unwrap_or(path.to_path_buf());
            let path_str = clean_windows_path(&abs_path.to_string_lossy());
            
            found_files_in_all_dirs.insert(path_str.clone());

            // Vérifier si c'est un type de fichier supporté
            let extension = path.extension()
                .and_then(|ext| ext.to_str())
                .map(|s| s.to_lowercase());
            
            let is_supported = match extension.as_deref() {
                Some(ext) => config.allowed_extensions.contains(&ext.to_string()),
                None => false,
            };
            
            if !is_supported {
                // Log only occasionally or for specific interesting extensions to avoid spamming
                continue;
            }
            
            if existing_docs.contains(&path_str) {
                skipped_files += 1;
                continue;
            }

            println!("📝 Found new file to index: {}", path_str);
            to_add.push((abs_path, extension, path_str));
        }
        println!("📂 Finished scanning folder: {} (found {} total files)", folder, files_checked_in_this_folder);
    }

    if !config.is_pro() && found_files_in_all_dirs.len() > 50 {
        println!("🛑 Quota reached: {} files found, limit is 50 for Free Edition.", found_files_in_all_dirs.len());
        return Err(anyhow::Error::msg("QUOTA_REACHED"));
    }

    // 2.5 Process Additions in PARALLEL using Rayon
    // We separate Extraction/Embedding (Heavy CPU) from Writing (I/O)
    use rayon::prelude::*;
    use std::sync::mpsc::channel;

    let (sender, receiver) = channel();
    
    // We use a parallel iterator to process files
    // The writer runs in the current thread (or we could spawn one, but waiting is simpler here)
    // Actually, simplest pattern: 
    // Spwan writer thread, run par_iter in main, join writer.
    
    let delta_path_base = index_path.to_path_buf();
    let writer_handle = std::thread::spawn(move || -> Result<usize> {
        let mut count = 0;
        println!("💾 Writer thread started for index: {}", delta_path_base.display());
        
        let storage = match crate::storage::LanceStorage::new(&delta_path_base) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("❌ Writer thread: Failed to open storage: {}", e);
                return Err(e);
            }
        };
            
        while let Ok(entries) = receiver.recv() {
            let mut b_docs = Vec::new();
            let mut b_chunks = Vec::new();
            let mut b_vectors = Vec::new();

            for entry in entries {
                if let DeltaEntry::Insert { doc, chunk, vec } = entry {
                    b_docs.push(doc);
                    b_chunks.push(chunk);
                    b_vectors.push(vec.to_f32().to_vec());
                    count += 1;
                }
            }
            if !b_docs.is_empty() {
                if let Err(e) = storage.insert_batch(b_docs, b_chunks, b_vectors) {
                    eprintln!("❌ Writer thread: Failed to insert batch: {}", e);
                    return Err(e);
                }
                println!("💾 Committed batch of {} chunks (Total: {})", count, count);
            }
        }
        println!("💾 Writer thread finished. Total chunks added: {}", count);
        Ok(count)
    });

    println!("🚀 Starting parallel extraction for {} files...", to_add.len());

    to_add.par_iter().for_each_with(sender.clone(), |s, (abs_path, extension, path_str)| {
        let result = match extension.as_deref() {
            Some("pdf") => import_pdf(abs_path),
            Some("docx") => import_docx(abs_path),
            Some("xlsx") => import_xlsx(abs_path),
            Some("txt") => import_txt(abs_path),
            Some("pptx") => import_pptx(abs_path),
            Some("md") => import_md(abs_path),
            Some("csv") => import_csv(abs_path),
            Some("html") | Some("htm") => import_html(abs_path),
            Some("eml") | Some("msg") => import_email(abs_path),
            Some("json") | Some("yaml") | Some("yml") => import_data(abs_path),
            _ => Ok(vec![]),
        };

        match result {
            Ok(entries) => {
                if !entries.is_empty() {
                    println!("✅ Extracted {} chunks from {}", entries.len(), path_str);
                    s.send(entries).ok(); // Send to writer
                }
            },
            Err(e) => eprintln!("❌ Error importing {}: {}", path_str, e),
        }
    });

    drop(sender);

    // Wait for writer to finish and propagate errors
    match writer_handle.join() {
        Ok(Ok(count)) => added_files = count,
        Ok(Err(e)) => return Err(e),
        Err(_) => return Err(anyhow::anyhow!("Writer thread panicked")),
    }

    // 3. Detect Deletions & Moves
    // Any doc that is in `existing_docs` BUT NOT in `found_files_in_all_dirs` AND starts with one of the `all_dir_scopes` is deleted.
    for doc in &existing_docs {
        let clean_doc = clean_windows_path(doc);
        
        let belongs_to_scope = all_dir_scopes.iter().any(|scope| clean_doc.starts_with(scope));
        if belongs_to_scope {
             if !found_files_in_all_dirs.contains(&clean_doc) {
                 println!("🗑️  Detected missing file (deleted/moved): {}", clean_doc);
                 let entry = DeltaEntry::Delete { doc: doc.clone() };
                 append_delta(index_path, &entry)?;
                 deleted_files += 1;
             }
        }
    }

    println!("📊 Summary: {} added, {} skipped, {} deleted", 
             added_files, skipped_files, deleted_files);

    Ok((added_files, skipped_files, deleted_files))
}

pub fn consolidate_index(_index_path: &Path) -> Result<()> {
    println!("ℹ️  LanceDB nativement consolidé, aucune action nécessaire !");
    Ok(())
}