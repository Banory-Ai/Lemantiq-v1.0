use std::collections::HashSet; // <-- FIX: Import HashSet

/// Score de qualité d'un chunk : 0.0 (bruit) à 1.0 (pur signal)
pub fn score_chunk_quality(chunk: &str, removed_zones: &HashSet<String>) -> f32 {
    let mut score = 1.0;
    
    // Pénalité si contient des lignes supprimées (résiduel)
    let lines: Vec<&str> = chunk.lines().collect();
    let noisy_lines = lines.iter()
        .filter(|l| removed_zones.contains(l.trim()))
        .count();
    
    if lines.is_empty() {
        return 0.0;
    }
    
    score -= (noisy_lines as f32 / lines.len() as f32) * 0.5;
    
    // Bonus si longueur optimale (300-400 car.)
    let len = chunk.len();
    if len < 100 {
        score *= 0.7; // Trop court
    } else if len > 600 {
        score *= 0.8; // Trop long, risque de dilution
    }
    
    // Bonus si entropie lexicale élevée (diversité)
    let words: Vec<&str> = chunk.split_whitespace().collect();
    let unique_ratio = unique_words_ratio(&words);
    if unique_ratio < 0.3 {
        score *= 0.6; // Redondant
    }
    
    score.max(0.0).min(1.0)
}

/// Ratio de mots uniques (entropie lexicale)
fn unique_words_ratio(words: &Vec<&str>) -> f32 {
    if words.is_empty() {
        return 0.0;
    }
    // FIX: HashSet is now imported
    let unique: HashSet<&str> = words.iter().copied().collect(); 
    unique.len() as f32 / words.len() as f32
}