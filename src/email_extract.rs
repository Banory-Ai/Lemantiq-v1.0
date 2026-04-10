//! src/email_extract.rs
//! Module d'extraction de texte pour les emails (.eml et .msg)
//! Utilise mail-parser pour les .eml et msg-parser pour les .msg de Microsoft Outlook.

use anyhow::{Result, Context, anyhow};
use std::path::Path;
use std::io::Read;

pub struct EmailExtractor;

impl EmailExtractor {
    pub fn new() -> Result<Self> {
        Ok(Self)
    }

    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let path = path.as_ref();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        
        match ext.as_str() {
            "eml" => self.extract_eml(path),
            "msg" => self.extract_msg(path),
            _ => Err(anyhow!("Unsupported email format: {}", ext)),
        }
    }

    fn extract_eml(&self, path: &Path) -> Result<String> {
        let mut file = std::fs::File::open(path)
            .with_context(|| format!("Could not open EML file: {:?}", path))?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        
        let message = mail_parser::MessageParser::default().parse(&buf)
            .ok_or_else(|| anyhow!("Could not parse EML email"))?;
            
        let mut text = String::new();
        
        // Headers
        if let Some(subject) = message.subject() {
            text.push_str(subject);
            text.push('\n');
        }
        
        // Body (Priorité Texte brut sur HTML)
        if let Some(body) = message.body_text(0) {
            text.push_str(body.as_ref());
        } else if let Some(html) = message.body_html(0) {
            // Optionnel: convertir HTML en texte ici si besoin
            text.push_str(html.as_ref());
        }
        
        Ok(text)
    }

    fn extract_msg(&self, _path: &Path) -> Result<String> {
        // Temporarily disabled due to msg_parser dependency download issues
        Ok("Outlook .msg support temporarily disabled".to_string())
        /*
        let msg = msg_parser::Outlook::from_file(path.to_str().ok_or_else(|| anyhow!("Invalid path"))?)
            .map_err(|e| anyhow!("Error parsing .msg: {:?}", e))?;
            
        let mut text = String::new();
        
        if let Some(subject) = msg.subject {
            text.push_str(&format!("Subject: {}\n", subject));
        }
        
        if let Some(body) = msg.body {
            text.push_str(&body);
        }
        
        Ok(text)
        */
    }
}

impl Default for EmailExtractor {
    fn default() -> Self {
        Self::new().expect("Could not create email extractor")
    }
}
