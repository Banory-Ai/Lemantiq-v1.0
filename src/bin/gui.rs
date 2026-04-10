#![windows_subsystem = "windows"]
slint::include_modules!();
use lemantiq::LoadedIndex;
use lemantiq::config::{load_config, save_config, AppConfig};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::rc::Rc;
use slint::{VecModel, ComponentHandle, Model};
use rfd::FileDialog;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = AppWindow::new()?;
    let ui_handle = ui.as_weak();

    // 1. Chargement de la configuration
    let config = load_config();
    
    // Wire up initial values
    let folders_model = Rc::new(VecModel::from(
        config.docs_folders.iter().map(|s| s.as_str().into()).collect::<Vec<slint::SharedString>>()
    ));
    ui.set_docs_folders(folders_model.clone().into());
    ui.set_max_size_mb(config.max_file_size_mb as i32);
    ui.set_ext_pdf(config.allowed_extensions.contains(&"pdf".to_string()));
    ui.set_ext_txt(config.allowed_extensions.contains(&"txt".to_string()));
    ui.set_ext_office(config.allowed_extensions.contains(&"docx".to_string()));
    ui.set_ext_csv(config.allowed_extensions.contains(&"csv".to_string()));
    ui.set_ext_json(config.allowed_extensions.contains(&"json".to_string()));
    ui.set_ext_html(config.allowed_extensions.contains(&"html".to_string()));
    ui.set_is_pro(config.is_pro());
    ui.set_license_key(config.license_key.as_str().into());
    
    // On utilise un RwLock pour pouvoir changer l'index dynamiquement si le dossier change
    let current_index = Arc::new(RwLock::new(None));

    if !config.docs_folders.is_empty() {
        let index_path = Path::new(&config.index_folder);
        if let Ok(idx) = LoadedIndex::load(index_path) {
            *current_index.write().unwrap() = Some(idx);
            ui.set_status(slint::format!("Index loaded: {}", config.index_folder));
        } else {
            ui.set_status("Folders configured, index needs creation (Sync Docs)".into());
        }
    } else {
        ui.set_status("Welcome! Please configure a folder in Settings.".into());
    }

    // 2. Settings callbacks
    ui.on_toggle_settings({
        let ui_handle = ui.as_weak();
        move || {
            let ui = ui_handle.unwrap();
            if ui.get_current_view() == "settings" {
                ui.set_current_view("search".into());
            } else {
                ui.set_current_view("settings".into());
            }
        }
    });

    ui.on_add_folder({
        let folders_model_clone = folders_model.clone();
        move || {
            if let Some(folder) = FileDialog::new().pick_folder() {
                 let path_str = folder.to_string_lossy().to_string();
                 folders_model_clone.push(path_str.into());
            }
        }
    });

    ui.on_remove_folder({
        let folders_model_clone = folders_model.clone();
        move |idx| {
             folders_model_clone.remove(idx as usize);
        }
    });

    ui.on_save_settings({
        let ui_handle = ui.as_weak();
        let folders_model_clone = folders_model.clone();
        let index_inner = Arc::clone(&current_index);
        
        move || {
            let ui = ui_handle.unwrap();
            let mut config = load_config();
            
            let mut new_folders = Vec::new();
            for i in 0..folders_model_clone.row_count() {
                if let Some(val) = folders_model_clone.row_data(i) {
                    new_folders.push(val.to_string());
                }
            }
            
            let folders_changed = config.docs_folders != new_folders;
            if folders_changed {
                *index_inner.write().unwrap() = None;
            }

            config.docs_folders = new_folders;
            config.max_file_size_mb = ui.get_max_size_mb() as u32;
            config.license_key = ui.get_license_key().to_string();
            
            let mut exts = Vec::new();
            if ui.get_ext_pdf() { exts.push("pdf".to_string()); }
            if ui.get_ext_txt() { 
                exts.push("txt".to_string()); exts.push("md".to_string()); 
                exts.push("eml".to_string()); exts.push("msg".to_string()); 
            }
            if ui.get_ext_office() { 
                exts.push("docx".to_string()); exts.push("xlsx".to_string()); 
                exts.push("pptx".to_string()); 
            }
            if ui.get_ext_csv() { exts.push("csv".to_string()); }
            if ui.get_ext_json() { 
                exts.push("json".to_string()); exts.push("yaml".to_string()); 
                exts.push("yml".to_string()); 
            }
            if ui.get_ext_html() { 
                exts.push("html".to_string()); exts.push("htm".to_string()); 
            }
            config.allowed_extensions = exts;
            ui.set_is_pro(config.is_pro());
            
            if let Err(e) = save_config(&config) {
                ui.set_status(slint::format!("Error saving config: {}", e));
            } else {
                // Build a coherent status message
                let mut msg = String::from("Settings saved.");
                if folders_changed {
                    msg.push_str(" Folders changed, please Sync Docs.");
                }
                if !config.license_key.is_empty() && !config.is_pro() {
                    msg.push_str(" License key is invalid.");
                } else if config.is_pro() {
                    msg.push_str(" Pro Edition active!");
                }
                ui.set_status(msg.into());
                if !folders_changed {
                    ui.set_current_view("search".into());
                }
            }
        }
    });

    // 3. Callback : Recherche (Search) — Non-bloquante
    ui.on_search({
        let ui_handle = ui.as_weak();
        let index_inner = Arc::clone(&current_index);
        
        move |query| {
            let ui = ui_handle.unwrap();
            let query_str = query.trim().to_string();
            
            if query_str.is_empty() {
                ui.set_results(Rc::new(VecModel::default()).into());
                return;
            }

            // Éviter les recherches concurrentes
            if ui.get_searching() {
                return;
            }

            // Vérification que l'index est chargé (rapide, sur le thread UI)
            {
                let index_lock = index_inner.read().unwrap();
                if index_lock.is_none() {
                    ui.set_status("Error: Please synchronize first (Sync Docs)".into());
                    return;
                }
            }

            ui.set_searching(true);
            ui.set_status(slint::format!("Searching: {}...", query_str));
            
            // Phase 1 : Embedding dans un thread séparé (partie CPU lourde)
            let ui_handle_thread = ui.as_weak();
            let index_inner_thread = Arc::clone(&index_inner);
            let query_display = query_str.clone();
            
            std::thread::spawn(move || {
                let query_prefixed = format!("query: {}", query_str);
                let embed_result = lemantiq::embed::embed(&query_prefixed);
                
                // Phase 2 : Retour sur le thread UI pour la recherche dans l'index
                // (LoadedIndex contient un tokio::runtime qui n'est pas Send)
                slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle_thread.upgrade() {
                        match embed_result {
                            Ok(vector) => {
                                let index_lock = index_inner_thread.read().unwrap();
                                if let Some(index) = &*index_lock {
                                    let search_results = index.search_hybrid(&vector, &query_str, 10);
                                    let slint_results: Vec<SearchResult> = search_results.into_iter().map(|r| {
                                        SearchResult {
                                            title: Path::new(&r.document).file_name().unwrap_or_default().to_string_lossy().to_string().into(),
                                            path: r.document.into(),
                                            snippet: r.snippet.into(),
                                            score: if r.score < 0.0 {
                                                "✓ Exact Lexical".into()
                                            } else {
                                                format!("{:.2}%", (1.0 - r.score.min(1.0)) * 100.0).into()
                                            },
                                        }
                                    }).collect();

                                    ui.set_status(slint::format!("Results for: {}", query_display));
                                    ui.set_results(Rc::new(VecModel::from(slint_results)).into());
                                }
                            }
                            Err(e) => {
                                ui.set_status(slint::format!("AI Error: {}", e));
                            }
                        }
                        ui.set_searching(false);
                    }
                }).unwrap();
            });
        }
    });

    // 4. Callback : Synchronisation (Sync)
    ui.on_sync({
        let ui_handle = ui.as_weak();
        let index_inner = Arc::clone(&current_index);
        let folders_model_sync = folders_model.clone();
        
        move || {
            let ui = ui_handle.unwrap();
            
            // 1. Collect CURRENT UI state instead of loading from disk
            // This ensures Sync works even if user hasn't clicked "Save Settings" yet.
            let mut sync_config = load_config(); 
            
            let mut folders = Vec::new();
            for i in 0..folders_model_sync.row_count() {
                if let Some(f) = folders_model_sync.row_data(i) {
                    folders.push(f.to_string());
                }
            }
            sync_config.docs_folders = folders;
            sync_config.max_file_size_mb = ui.get_max_size_mb() as u32;
            sync_config.license_key = ui.get_license_key().to_string();
            
            let mut exts = Vec::new();
            if ui.get_ext_pdf() { exts.push("pdf".to_string()); }
            if ui.get_ext_txt() { 
                exts.push("txt".to_string()); exts.push("md".to_string()); 
                exts.push("eml".to_string()); exts.push("msg".to_string()); 
            }
            if ui.get_ext_office() { 
                exts.push("docx".to_string()); exts.push("xlsx".to_string()); 
                exts.push("pptx".to_string()); 
            }
            if ui.get_ext_csv() { exts.push("csv".to_string()); }
            if ui.get_ext_json() { 
                exts.push("json".to_string()); exts.push("yaml".to_string()); 
                exts.push("yml".to_string()); 
            }
            if ui.get_ext_html() { 
                exts.push("html".to_string()); exts.push("htm".to_string()); 
            }
            sync_config.allowed_extensions = exts;

            ui.set_syncing(true);
            ui.set_status("Analyzing files...".into());
            
            let ui_handle_thread = ui.as_weak();
            let index_inner_thread = Arc::clone(&index_inner);
            let config_thread = sync_config; 

            std::thread::spawn(move || {
                let result = lemantiq::sync_directories(&config_thread);
                let index_path_thread = PathBuf::from(&config_thread.index_folder);
                
                slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle_thread.upgrade() {
                        match result {
                            Ok((added, skipped, deleted)) => {
                                ui.set_status(slint::format!("Success: +{} added, {} skipped, -{} deleted", added, skipped, deleted));
                                
                                // Recharger l'index après sync
                                if let Ok(idx) = LoadedIndex::load(&index_path_thread) {
                                    *index_inner_thread.write().unwrap() = Some(idx);
                                }
                            }
                            Err(e) => {
                                let err_msg = e.to_string();
                                if err_msg.contains("QUOTA_REACHED") {
                                    ui.set_show_quota_popup(true);
                                    ui.set_status("Error: Free version limit reached.".into());
                                } else {
                                    ui.set_status(slint::format!("Sync failed: {}", e));
                                }
                            }
                        }
                        ui.set_syncing(false);
                    }
                }).unwrap();
            });
        }
    });

    // 5. Callback : Upgrade Pro
    ui.on_open_pro_link(|| {
        if let Err(e) = open::that("https://lemantiq.com/pricing") {
            eprintln!("Failed to open browser: {}", e);
        }
    });
    
    ui.on_open_index_dir(|| {
        let config = load_config();
        let path = Path::new(&config.index_folder);
        if path.exists() {
             let _ = open::that(path);
        } else {
             // Si le dossier n'existe pas encore (pas de sync), on ouvre le parent
             if let Some(parent) = path.parent() {
                 let _ = open::that(parent);
             }
        }
    });

    // Remove the dummy on_browse to compile successfully
    // ui.on_browse est supprimé;

    ui.run()?;
    Ok(())
}
