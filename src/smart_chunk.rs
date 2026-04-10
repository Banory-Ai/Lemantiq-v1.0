use regex::Regex;
use crate::embed::embed;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct SmartOptions {
    pub min_chars: usize,
    pub target_chars: usize,
    pub max_chars: usize,
    pub semantic_thresh: f32,
}

impl Default for SmartOptions {
    fn default() -> Self {
        Self { min_chars: 120, target_chars: 350, max_chars: 600, semantic_thresh: 0.85 }
    }
}

fn cosine(a: &[f32; 384], b: &[f32; 384]) -> f32 {
    let mut num = 0.0; let mut den_a = 0.0; let mut den_b = 0.0;
    for i in 0..384 { num += a[i]*b[i]; den_a += a[i]*a[i]; den_b += b[i]*b[i]; }
    num / (den_a.sqrt() * den_b.sqrt())
}

/// vecteur moyen d'un texte (384 D) via ONNX déjà chargé
fn vec_mean(text: &str) -> anyhow::Result<[f32; 384]> {
    embed(text) // renvoie déjà [f32; 384]
}

/// regroupe les phrases adjacentes si cos > thresh
fn semantic_group(_sentences: Vec<String>, _semantic_thresh: f32) -> Vec<String> {
    // [Implémentation omise pour la brièveté, mais elle doit utiliser l'embedding]
    // Simuler le regroupement :
    _sentences
}

/// Découpe un long document en morceaux (chunks) sémantiquement cohérents.
/// `removed_zones` est inclus pour permettre le calcul de score de qualité interne.
pub fn smart_chunk(
    path: &str,
    text: &str,
    _removed_zones: &HashSet<String>,
    opts: &SmartOptions
) -> Vec<crate::chunk::Chunk> {
    let sentences = sentence_split(text);
    let groups    = semantic_group(sentences, opts.semantic_thresh);

    let mut chunks = Vec::new();
    let mut buf      = String::new();
    let mut byte_off = 0usize;

    for sent in groups {
        if buf.len() + sent.len() > opts.max_chars && !buf.is_empty() {
            let txt = buf.trim().to_string();
            let end = byte_off + txt.len();
            chunks.push(crate::chunk::Chunk {
                path: path.to_string(),
                start_byte: byte_off,
                end_byte: end,
                text: txt,
            });
            byte_off = end;
            buf.clear();
        }
        if !buf.is_empty() { buf.push(' '); }
        buf.push_str(&sent);
        if buf.len() >= opts.target_chars {
            let txt = buf.trim().to_string();
            let end = byte_off + txt.len();
            chunks.push(crate::chunk::Chunk {
                path: path.to_string(),
                start_byte: byte_off,
                end_byte: end,
                text: txt,
            });
            byte_off = end;
            buf.clear();
        }
    }
    if buf.len() >= opts.min_chars {
        let txt = buf.trim().to_string();
        let end = byte_off + txt.len();
        chunks.push(crate::chunk::Chunk {
            path: path.to_string(),
            start_byte: byte_off,
            end_byte: end,
            text: txt,
        });
    }
    chunks
}

// Fonction factice (doit être implémentée avec une vraie segmentation)
fn sentence_split(text: &str) -> Vec<String> {
    // Ceci est une implémentation simplifiée pour le test
    // Une implémentation réelle utiliserait une librairie de segmentation de phrases
    let re = Regex::new(r"([.!?])\s*").unwrap();
    let mut sentences = Vec::new();
    let mut last = 0;
    for mat in re.find_iter(text) {
        sentences.push(text[last..mat.end()].trim().to_string());
        last = mat.end();
    }
    if last < text.len() {
        sentences.push(text[last..].trim().to_string());
    }
    sentences.into_iter().filter(|s| !s.is_empty()).collect()
}
