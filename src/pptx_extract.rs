//! src/pptx_extract.rs
//! Module d'extraction de texte pour les fichiers PowerPoint (.pptx)
//! Utilise rustypptx pour extraire le texte des diapositives.

use anyhow::{Result, Context, anyhow};
use std::path::Path;
use rustypptx::parse_pptx;

pub struct PptxExtractor;

impl PptxExtractor {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let path = path.as_ref();
        let pptx = parse_pptx(path)
            .map_err(|e| anyhow!("Error loading PPTX file: {:?}", e))?;
        
        let mut full_text = String::new();
        
        // Extraction du texte de toutes les diapositives
        for slide in pptx.slides {
            for text_element in slide.text_elements {
                full_text.push_str(&text_element.text);
                full_text.push('\n');
            }
            full_text.push_str("\n---\n"); // Séparateur de diapositive
        }
        
        Ok(full_text)
    }
}

impl Default for PptxExtractor {
    fn default() -> Self {
        Self::new().expect("Could not create PPTX extractor")
    }
}
