//! src/md_extract.rs
//! Module d'extraction de texte pour les fichiers Markdown (.md)
//! Utilise pulldown-cmark pour parser le markdown et extraire le texte brut.

use anyhow::{Result, Context};
use std::path::Path;
use pulldown_cmark::{Parser, Event, Tag, TagEnd};

pub struct MarkdownExtractor;

impl MarkdownExtractor {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let content = std::fs::read_to_string(path.as_ref())
            .with_context(|| format!("Could not read markdown file: {:?}", path.as_ref()))?;
        
        let parser = Parser::new(&content);
        let mut text = String::new();
        
        for event in parser {
            match event {
                Event::Text(t) | Event::Code(t) => {
                    text.push_str(&t);
                }
                Event::Start(Tag::Paragraph) | Event::Start(Tag::Heading { .. }) => {
                    text.push('\n');
                }
                Event::End(TagEnd::Paragraph) | Event::End(TagEnd::Heading(_)) => {
                    text.push('\n');
                }
                Event::SoftBreak | Event::HardBreak => {
                    text.push('\n');
                }
                _ => {}
            }
        }
        
        Ok(text)
    }
}

impl Default for MarkdownExtractor {
    fn default() -> Self {
        Self::new().expect("Could not create Markdown extractor")
    }
}
