use std::collections::{HashMap, HashSet};
use regex::Regex;

pub struct DocumentCleaner {
    patterns: Vec<Regex>,
    repetition_threshold: usize,
}

impl DocumentCleaner {
    pub fn new() -> Self {
        // Pattern multi-langues, insensible à la casse
        let regex_patterns = vec![
            r"(?i)page\s+\d+\s*/\s*\d+",          // "Page 3/47"
            r"(?i)efast-?b.*part\s+[ivx]+",      // "EFAST-B Part I"
            r"(?i)for\s+official\s+use\s+only",   // Marquage
            r"(?i)unclassified|confidential",     // Classification
            r"(?i)\b\d{1,3}\s*/\s*\d{1,3}\b",    // Numéros de page seuls
            r"(?i)specification|version\s+\d+",   // Métadonnées répétitives
        ];

        Self {
            patterns: regex_patterns.iter()
                .map(|p| Regex::new(p).unwrap())
                .collect(),
            repetition_threshold: 3, // Doit apparaître sur ≥3 pages
        }
    }

    /// Détecte statistiquement les lignes répétitives sur plusieurs pages
    pub fn detect_repetitive_zones(&self, text: &str) -> HashSet<String> {
        let mut line_stats: HashMap<String, usize> = HashMap::new();
        let mut repetitive = HashSet::new();

        // Comptage par ligne normalisée
        for line in text.lines() {
            let normalized = line.trim().to_lowercase();
            if normalized.len() > 15 { // Ignore les lignes trop courtes
                *line_stats.entry(normalized).or_insert(0) += 1;
            }
        }

        // Marquer comme bruit si : pattern matché OU fréquence élevée
        for (line, count) in line_stats {
            let is_pattern = self.patterns.iter().any(|re| re.is_match(&line));
            if is_pattern || count >= self.repetition_threshold {
                repetitive.insert(line);
            }
        }

        repetitive
    }

    /// Nettoie le texte et retourne les métadonnées extraites
    pub fn clean(&self, text: &str) -> (String, HashSet<String>) {
        let zones = self.detect_repetitive_zones(text);
        
        let cleaned: String = text
            .lines()
            .filter(|line| {
                let normalized = line.trim().to_lowercase();
                !normalized.is_empty() && 
                !zones.contains(&normalized) &&
                !self.patterns.iter().any(|re| re.is_match(&normalized))
            })
            .collect::<Vec<_>>()
            .join("\n");

        (cleaned, zones)
    }
}