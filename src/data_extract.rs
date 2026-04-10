//! src/data_extract.rs
//! Module d'extraction de texte pour les fichiers JSON et YAML (.json, .yaml, .yml)
//! Lit et formate les données structurées.

use anyhow::{Result, Context, anyhow};
use std::path::Path;

pub struct DataExtractor;

impl DataExtractor {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let path = path.as_ref();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let content = std::fs::read_to_string(path)?;
        
        match ext.as_str() {
            "json" => self.extract_json(&content),
            "yaml" | "yml" => self.extract_yaml(&content),
            _ => Err(anyhow!("Format de données non supporté: {}", ext)),
        }
    }

    fn extract_json(&self, content: &str) -> Result<String> {
        let v: serde_json::Value = serde_json::from_str(content)?;
        Ok(serde_json::to_string_pretty(&v)?)
    }

    fn extract_yaml(&self, content: &str) -> Result<String> {
        let v: serde_yaml::Value = serde_yaml::from_str(content)?;
        Ok(serde_yaml::to_string(&v)?)
    }
}

impl Default for DataExtractor {
    fn default() -> Self {
        Self::new().expect("Could not create data extractor")
    }
}
