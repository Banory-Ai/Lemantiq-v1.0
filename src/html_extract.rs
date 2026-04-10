//! src/html_extract.rs
//! Module d'extraction de texte pour les fichiers HTML (.html, .htm)
//! Utilise html2text pour convertir le HTML en texte brut.

use anyhow::{Result, Context};
use std::path::Path;
use html2text::from_read;

pub struct HtmlExtractor;

impl HtmlExtractor {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let file = std::fs::File::open(path.as_ref())
            .with_context(|| format!("Could not open HTML file: {:?}", path.as_ref()))?;
        
        let text = from_read(file, 120); // Largeur de ligne (120)
        
        Ok(text)
    }
}

impl Default for HtmlExtractor {
    fn default() -> Self {
        Self::new().expect("Could not create HTML extractor")
    }
}
