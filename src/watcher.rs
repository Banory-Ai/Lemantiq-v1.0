use notify::{Watcher, RecursiveMode, EventKind};
use std::path::{Path, PathBuf};
use std::time::Duration;
use crate::{append_delta, DeltaEntry};
use crate::index::{import_pdf, import_docx, import_xlsx, import_txt};
use std::sync::mpsc::channel;

pub fn watch_directory(dir: &Path, index_path: &Path) -> anyhow::Result<()> {
    let (tx, rx) = channel();
    let mut watcher = notify::recommended_watcher(tx)?;
    
    watcher.watch(dir, RecursiveMode::Recursive)?;
    println!("👀 Watching directory {} (Native Rust)...", dir.display());

    // Use a HashSet to accumulate changed paths and debounce multiple events
    let mut pending_changes: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();

    loop {
        // We wait for an event with a 500ms timeout
        // If we get events, we collect their paths.
        // If we get a timeout and have pending changes, it means things have settled -> we process them.
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(Ok(event)) => {
                for path in event.paths {
                    if is_valid_file(&path) {
                        pending_changes.insert(path);
                    }
                }
            }
            Ok(Err(e)) => eprintln!("Watch error: {:?}", e),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if !pending_changes.is_empty() {
                    for path in pending_changes.drain() {
                        if let Err(e) = process_file(&path, index_path) {
                            eprintln!("❌ Error processing {}: {}", path.display(), e);
                        }
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                println!("Watcher disconnected.");
                break;
            }
        }
    }
    
    Ok(())
}

fn is_valid_file(path: &Path) -> bool {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    matches!(ext.as_str(), "pdf" | "docx" | "xlsx" | "txt")
}

fn process_file(path: &Path, index_path: &Path) -> anyhow::Result<()> {
    let canon_path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let path_str = canon_path.to_string_lossy().to_string();

    // 1. Always mark the document as soft-deleted first (removes old versions if any)
    let delete_entry = DeltaEntry::Delete { doc: path_str.clone() };
    append_delta(index_path, &delete_entry)?;

    // 2. If the file still exists, we extract and insert its new chunks
    if path.exists() && path.is_file() {
        println!("🔄 Processing file: {}", path.display());
        let extension = path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        let entries = match extension.as_str() {
            "pdf" => import_pdf(&canon_path)?,
            "docx" => import_docx(&canon_path)?,
            "xlsx" => import_xlsx(&canon_path)?,
            "txt" => import_txt(&canon_path)?,
            _ => return Ok(()),
        };

        if entries.is_empty() {
            return Ok(());
        }

        let total = entries.len();
        for entry in entries {
            append_delta(index_path, &entry)?;
        }
        println!("✅ Re-indexed {} chunks for {}", total, canon_path.display());
    } else {
        println!("🗑️  Deleted file from index: {}", path_str);
    }
    
    Ok(())
}
