//! src/csv_extract.rs
//! Module d'extraction de texte pour les fichiers CSV (.csv)
//! Lit les fichiers CSV et les formate comme des lignes de texte brut.

use anyhow::{Result, Context};
use std::path::Path;
use csv::ReaderBuilder;

pub struct CsvExtractor;

impl CsvExtractor {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let mut rdr = ReaderBuilder::new()
            .has_headers(true)
            .from_path(path.as_ref())
            .with_context(|| format!("Could not open CSV file: {:?}", path.as_ref()))?;
        
        let mut text = String::new();
        
        // Entêtes
        if let Ok(headers) = rdr.headers() {
            for h in headers {
                text.push_str(h);
                text.push(' ');
            }
            text.push('\n');
        }
        
        // Lignes
        for result in rdr.records() {
            let record = result.with_context(|| "Error reading a CSV line")?;
            for field in record.iter() {
                text.push_str(field);
                text.push(' ');
            }
            text.push('\n');
        }
        
        Ok(text)
    }
}

impl Default for CsvExtractor {
    fn default() -> Self {
        Self::new().expect("Could not create CSV extractor")
    }
}
