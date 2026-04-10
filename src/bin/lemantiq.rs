//! src/bin/lemantiq.rs
//! CLI principale – ajout de la variante « build-json »

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::io::Write;

#[derive(Parser)]
#[command(name = "lemantiq")]
#[command(about = "Fast, offline semantic search for developers")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build an index from a directory
    Index {
        /// Directory to index
        dir: PathBuf,
        /// Output index file
        out: PathBuf,
        /// Enable paragraph-level chunking (ignored when using Docling)
        #[arg(long)]
        chunked: bool,
    },
    /// Build an index from a Docling JSONL file
    BuildJson {
        /// JSONL file produced by Docling
        jsonl: PathBuf,
        /// Output index file
        out: PathBuf,
    },
    /// Search in an existing index
    Search {
        /// Query text
        query: String,
        /// Index file
        index: PathBuf,
        /// Number of results
        #[arg(short, long, default_value = "5")]
        k: usize,
        /// Enable precise re-scoring of chunks (slower but more accurate)
        #[arg(long)]
        precise: bool,
        /// Enable hybrid search (Semantic + Keyword)
        #[arg(long)]
        hybrid: bool,
    },
    /// Interactive REPL mode (keeps index in memory)
    Repl {
        /// Index file
        index: PathBuf,
        /// Number of results
        #[arg(short, long, default_value = "5")]
        k: usize,
        /// Enable hybrid search (Semantic + Keywords)
        #[arg(long)]
        hybrid: bool,
    },
    /// Insert a new document into an existing index
    Insert {
        /// File to insert (PDF)
        file: PathBuf,
        /// Index file
        index: PathBuf,
    },
    /// Delete a document from the index (soft-delete)
    Delete {
        /// Path of the document to delete (must match exact path in index)
        doc: String,
        /// Index file
        index: PathBuf,
    },
    /// Synchronize a directory with the index (add new files, remove deleted ones)
    Sync {
        /// Directory to synchronize
        dir: PathBuf,
        /// Index file
        index: PathBuf,
    },
    /// Continuously watch a directory for live updates to the index
    Watch {
        /// Directory to watch
        dir: PathBuf,
        /// Index file
        index: PathBuf,
    },
    /// Consolidate delta into main index
    Consolidate {
        /// Index file
        index: PathBuf,
    },
    /// Check index integrity

    /// Check index integrity
    Check {
        /// Index file to verify
        index: PathBuf,
        /// Delete the index if it is corrupted
        #[arg(long)]
        delete: bool,
    },
    /// Export all chunks of a given file (pattern) to CSV
    ExportFile {
        /// Part of file name (ex: "WDNSSVM2QPMMUUDT4YEHYDPAALFYP2O7")
        pattern: String,
        /// Index file
        index: PathBuf,
        /// Output CSV file
        #[arg(short, long, default_value = "export.csv")]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Index { dir, out, chunked: _ } => {
            lemantiq::index::build_index(&dir, &out)?;
            println!("✅ Index built: {}", out.display());
        }
        Commands::BuildJson { jsonl, out } => {
            lemantiq::index::build_index(&jsonl, &out)?;
            println!("✅ Index built: {}", out.display());
        }
        Commands::Search {
            query,
            index,
            k,
            precise,
            hybrid,
        } => {
            #[cfg(feature = "multilingual")]
            let query_vec = lemantiq::embed::multilm::embed(&query)?;

            #[cfg(not(feature = "multilingual"))]
            {
                eprintln!("❌ Multilingual feature not enabled. Rebuild with --features multilingual");
                std::process::exit(1);
            }

            let start = std::time::Instant::now();
            let results = if hybrid {
                let loaded_index = lemantiq::LoadedIndex::load(&index)?;
                loaded_index.search_hybrid(&query_vec, &query, k)
            } else if precise {
                lemantiq::search::search_rescored(&query_vec, &index, k)?
            } else {
                lemantiq::search(&query_vec, &index, k)?
            };
            let elapsed = start.elapsed();

            for (i, res) in results.iter().enumerate() {
                println!("{}. {:.3} – {}", i + 1, res.score, res.document);
                println!("   {}", res.snippet);
            }
            println!("\n🔍 Search took {:.3} ms", elapsed.as_secs_f64() * 1000.0);
        }
        Commands::Repl { index, k, hybrid } => {
            println!("🚀 Loading index from {}...", index.display());
            let loaded_index = lemantiq::LoadedIndex::load(&index)?;
            
            if hybrid {
                println!("✅ Index loaded. Hybrid search enabled (Semantic + Keywords).");
            } else {
                println!("✅ Index loaded. Semantic search mode.");
            }
            println!("Type your query (or 'quit' to exit).");

            let stdin = std::io::stdin();
            let mut stdout = std::io::stdout();

            loop {
                print!("> ");
                stdout.flush()?;

                let mut query = String::new();
                if stdin.read_line(&mut query)? == 0 {
                    break;
                }
                let query = query.trim();
                if query == "quit" || query == "exit" {
                    break;
                }
                if query.is_empty() {
                    continue;
                }

                #[cfg(feature = "multilingual")]
                let query_vec = match lemantiq::embed::multilm::embed(query) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("❌ Error embedding query: {}", e);
                        continue;
                    }
                };

                #[cfg(not(feature = "multilingual"))]
                {
                    eprintln!("❌ Multilingual feature not enabled.");
                    break;
                }

                let start = std::time::Instant::now();
                let results = if hybrid {
                    loaded_index.search_hybrid(&query_vec, query, k)
                } else {
                    loaded_index.search(&query_vec, k)
                };
                let elapsed = start.elapsed();
                
                println!("Search done in {:.3} ms", elapsed.as_secs_f64() * 1000.0);

                for (i, res) in results.iter().enumerate() {
                    println!("{}. {:.3} – {}", i + 1, res.score, res.document);
                    println!("   {}", res.snippet);
                }
            }
        }
        Commands::Insert { file, index } => {
            // Normalisation du chemin
            let file = std::fs::canonicalize(&file).unwrap_or(file);
            let _path_string = file.to_string_lossy();
            let extension = file.extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_lowercase())
                .unwrap_or_default();

            println!("📄 Extracting {}...", file.display());

            let entries = match extension.as_str() {
                "pdf" => lemantiq::import_pdf(&file),
                "docx" => lemantiq::import_docx(&file),
                "xlsx" => lemantiq::import_xlsx(&file),
                "txt" => lemantiq::import_txt(&file),
                _ => {
                    eprintln!("❌ Unsupported file type: .{} (Only PDF, DOCX, XLSX, TXT supported)", extension);
                    return Ok(());
                }
            }?;

            if entries.is_empty() {
                println!("⚠️ No text extracted from file.");
                return Ok(());
            }

            let total_chunks = entries.len();
            for entry in entries {
                lemantiq::append_delta(&index, &entry)?;
            }
            
            println!("✅ Inserted {} chunks from {}", total_chunks, file.display());
            println!("ℹ️  Delta saved to {}.delta", index.display());
        }
        Commands::Delete { doc, index } => {
            let entry = lemantiq::DeltaEntry::Delete {
                doc: doc.clone(),
            };
            lemantiq::append_delta(&index, &entry)?;
            println!("✅ Marked document as deleted: {}", doc);
            println!("ℹ️  This is a soft-delete. Run 'consolidate' to permanently remove it.");
        }
        Commands::Sync { dir, index } => {
            println!("🔄 Synchronizing directory: {}", dir.display());
            let mut config = lemantiq::config::AppConfig::default();
            config.docs_folders = vec![dir.to_string_lossy().to_string()];
            config.index_folder = index.to_string_lossy().to_string();
            
            let (added, skipped, deleted) = lemantiq::sync_directories(&config)?;
            println!("✅ Sync complete:");
            println!("   {} files added", added);
            println!("   {} files skipped (already indexed)", skipped);
            println!("   {} files deleted (no longer exist)", deleted);
            if added > 0 || deleted > 0 {
                println!("ℹ️  Delta updated in {}", index.display());
            }
        }
        Commands::Watch { dir, index } => {
            lemantiq::watcher::watch_directory(&dir, &index)?;
        }
        Commands::Consolidate { index } => {
            lemantiq::consolidate_index(&index)?;
        }
        Commands::Check { index, delete } => {
            match lemantiq::index::check_index(&index) {
                Ok(info) => println!("✅ Index valide : {}", info),
                Err(e) => {
                    eprintln!("❌ Index corrompu : {}", e);
                    if delete {
                        std::fs::remove_file(&index).ok();
                        println!("🗑️  Index supprimé. Relancez `lemantiq index` pour le reconstruire.");
                    }
                }
            }
        }
        Commands::ExportFile {
            pattern,
            index,
            output,
        } => {
            lemantiq::index::export_file_chunks(&pattern, &index, &output)?;
            println!("✅ Exporté dans {}", output.display());
        }
    }

    Ok(())
}