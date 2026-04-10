use anyhow::{Context, Result};
use lemantiq::pdf_extract::PdfExtractor;
use serde_json;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use walkdir::WalkDir;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() < 2 || args.len() > 3 {
        eprintln!("Usage: extract_rust <input_folder> [output_file.jsonl]");
        std::process::exit(1);
    }

    let input_dir = PathBuf::from(&args[1]);
    let output_file = args.get(2).map(PathBuf::from);

    if !input_dir.exists() {
        anyhow::bail!("Folder '{}' does not exist", input_dir.display());
    }

    eprintln!("📁 Folder : {}", input_dir.display());

    // Collecter tous les fichiers PDF
    let pdf_files: Vec<PathBuf> = WalkDir::new(&input_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case("pdf"))
                .unwrap_or(false)
        })
        .map(|e| e.path().to_path_buf())
        .collect();

    eprintln!("📄 Fichiers PDF trouvés : {}", pdf_files.len());

    if pdf_files.is_empty() {
        eprintln!("⚠️  Aucun fichier PDF trouvé");
        return Ok(());
    }

    // Créer l'extracteur
    eprintln!("🚀 Initialisation de Pdfium (moteur Chrome)...");
    let extractor = PdfExtractor::new()
        .context("Could not initialize PDF extractor")?;

    // Préparer la sortie
    let mut writer: Box<dyn Write> = if let Some(output_path) = output_file {
        eprintln!("💾 Sortie vers : {} (UTF-8)", output_path.display());
        Box::new(BufWriter::new(
            File::create(&output_path)
                .with_context(|| format!("Could not create {}", output_path.display()))?,
        ))
    } else {
        Box::new(BufWriter::new(std::io::stdout()))
    };

    // Traiter chaque PDF
    for pdf_path in &pdf_files {
        let relative_path = pdf_path
            .strip_prefix(&input_dir)
            .unwrap_or(pdf_path)
            .display()
            .to_string();

        match extractor.extract(pdf_path) {
            Ok(extraction) => {
                eprintln!("✅ {}", pdf_path.file_name().unwrap().to_string_lossy());

                // Écrire chaque segment en JSONL
                for segment in extraction.segments {
                    let record = serde_json::json!({
                        "path": relative_path,
                        "page": segment.page,
                        "type": segment.segment_type,
                        "text": segment.text
                    });

                    writeln!(writer, "{}", serde_json::to_string(&record)?)?;
                }
            }
            Err(e) => {
                eprintln!(
                    "❌ Error with {} : {}",
                    pdf_path.file_name().unwrap().to_string_lossy(),
                    e
                );
            }
        }
    }

    writer.flush()?;
    eprintln!("✨ Extraction terminée !");

    Ok(())
}
