use serde::{Serialize, Deserialize};
use std::fs;
use std::path::{Path, PathBuf};
use anyhow::{Result, Context};
use directories::ProjectDirs;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    #[serde(default)]
    pub docs_folders: Vec<String>,
    pub index_folder: String,
    
    #[serde(default = "default_max_size")]
    pub max_file_size_mb: u32,
    
    #[serde(default = "default_allowed_extensions")]
    pub allowed_extensions: Vec<String>,

    #[serde(default)]
    pub license_key: String,
}

impl AppConfig {
    pub fn is_pro(&self) -> bool {
        if self.license_key.is_empty() { return false; }
        
        // Format attendu: LMQ-XXXX-XXXX-XXXX
        let parts: Vec<&str> = self.license_key.split('-').collect();
        if parts.len() != 4 || parts[0] != "LMQ" {
            return false;
        }

        // Algorithme de validation hors-ligne (Checksum simple)
        // On vérifie que la somme ASCII des 3 groupes de blocs
        // correspond à un pattern spécifique
        let mut total_sum: u32 = 0;
        for i in 1..4 {
            if parts[i].len() != 4 { return false; }
            for c in parts[i].chars() {
                total_sum += c as u32;
            }
        }
        
        // La "magie" : la somme totale doit être un multiple de 13
        // et se terminer par un chiffre spécifique (ex: 7)
        // C'est suffisant pour décourager les essais au hasard.
        (total_sum % 13 == 0) && (total_sum % 10 == 7)
    }
}

fn default_max_size() -> u32 {
    50
}

fn default_allowed_extensions() -> Vec<String> {
    vec![
        "pdf", "docx", "xlsx", "pptx", "md", "txt", "eml", "msg"
    ].into_iter().map(String::from).collect()
}

fn get_config_dir() -> Result<PathBuf> {
    let proj_dirs = ProjectDirs::from("com", "Lemantiq", "Lemantiq")
        .context("Could not determine user data directory")?;
    let config_dir = proj_dirs.config_dir();
    if !config_dir.exists() {
        fs::create_dir_all(config_dir)?;
    }
    Ok(config_dir.to_path_buf())
}

pub fn get_default_index_dir() -> Result<PathBuf> {
    let proj_dirs = ProjectDirs::from("com", "Lemantiq", "Lemantiq")
        .context("Could not determine user data directory")?;
    let data_dir = proj_dirs.data_dir();
    let index_dir = data_dir.join("lemantiq_index");
    if !index_dir.exists() {
        fs::create_dir_all(&index_dir)?;
    }
    Ok(index_dir)
}

impl Default for AppConfig {
    fn default() -> Self {
        let index_folder = get_default_index_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "lemantiq_index".to_string());
            
        Self {
            docs_folders: Vec::new(),
            index_folder,
            max_file_size_mb: default_max_size(),
            allowed_extensions: default_allowed_extensions(),
            license_key: String::new(),
        }
    }
}

pub fn load_config() -> AppConfig {
    // 1. Check for LOCAL config first (optimal for dev and portable use)
    let local_config = Path::new("config.json");
    if local_config.exists() {
        if let Ok(content) = fs::read_to_string(local_config) {
            if let Ok(config) = serde_json::from_str::<AppConfig>(&content) {
                println!("📂 Using LOCAL configuration: {:?}", local_config);
                return config;
            }
        }
    }

    // 2. Fallback to STANDARD AppData directory
    if let Ok(config_dir) = get_config_dir() {
        let config_path = config_dir.join("config.json");
        if config_path.exists() {
            if let Ok(content) = fs::read_to_string(&config_path) {
                if let Ok(mut config) = serde_json::from_str::<AppConfig>(&content) {
                    // Backwards compatibility
                    if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&content) {
                        if let Some(old_folder) = json_val.get("docs_folder").and_then(|v| v.as_str()) {
                            if !old_folder.is_empty() && config.docs_folders.is_empty() {
                                config.docs_folders.push(old_folder.to_string());
                            }
                        }
                    }
                    return config;
                }
            }
        }
    }
    AppConfig::default()
}

pub fn save_config(config: &AppConfig) -> Result<()> {
    let config_dir = get_config_dir()?;
    let config_path = config_dir.join("config.json");
    let content = serde_json::to_string_pretty(config)?;
    fs::write(config_path, content)?;
    Ok(())
}
