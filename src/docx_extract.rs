//! DOCX text extraction module
//! Uses docx-rs to extract text from Word documents

use anyhow::{Context, Result};
use std::io::Read;
use std::path::Path;

/// DOCX text extractor
pub struct DocxExtractor;

impl DocxExtractor {
    /// Create a new DOCX extractor
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    /// Extract text from a DOCX file
    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let path = path.as_ref();
        
        // Read the file into a byte buffer
        let mut file = std::fs::File::open(path)
            .with_context(|| format!("Cannot open DOCX file: {:?}", path))?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)
            .with_context(|| format!("Cannot read DOCX file: {:?}", path))?;
        
        // Parse the DOCX using docx-rs
        let docx = docx_rs::read_docx(&buf)
            .map_err(|e| anyhow::anyhow!("Failed to parse DOCX: {:?}", e))?;

        // Extract all text from paragraphs
        let mut text = String::new();

        for child in docx.document.children {
            if let docx_rs::DocumentChild::Paragraph(para) = child {
                for child in para.children {
                    if let docx_rs::ParagraphChild::Run(run) = child {
                        for child in run.children {
                            if let docx_rs::RunChild::Text(t) = child {
                                text.push_str(&t.text);
                            }
                        }
                    }
                }
                text.push('\n');
            }
        }

        Ok(text)
    }
}

impl Default for DocxExtractor {
    fn default() -> Self {
        Self::new().expect("Cannot create DOCX extractor")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extractor_creation() {
        let extractor = DocxExtractor::new();
        assert!(extractor.is_ok());
    }
}
