use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Serialize, Deserialize, Default)]
pub struct BM25Index {
    /// Map Term -> List of (ChunkIndex, TermFreq)
    pub inverted_index: HashMap<String, Vec<(u32, u32)>>,
    /// Length of each chunk (number of tokens)
    pub chunk_lengths: Vec<u32>,
    /// Average chunk length
    pub avgdl: f32,
    /// Total number of chunks
    pub num_chunks: usize,
}

impl BM25Index {
    pub fn new() -> Self {
        Self::default()
    }

    /// Tokenize text into words (lowercase, alphanumeric only)
    pub fn tokenize(text: &str) -> Vec<String> {
        text.unicode_words()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 2 && !w.chars().all(char::is_numeric)) // Filter short words and numbers
            .collect()
    }

    /// Add a chunk to the index
    pub fn add_chunk(&mut self, chunk_idx: u32, text: &str) {
        let tokens = Self::tokenize(text);
        let len = tokens.len() as u32;
        self.chunk_lengths.push(len);
        self.num_chunks += 1;

        let mut counts = HashMap::new();
        for token in tokens {
            *counts.entry(token).or_insert(0) += 1;
        }

        for (term, count) in counts {
            self.inverted_index
                .entry(term)
                .or_insert_with(Vec::new)
                .push((chunk_idx, count));
        }
    }

    /// Finalize index (calculate avgdl)
    pub fn finalize(&mut self) {
        if self.num_chunks > 0 {
            let total_len: u32 = self.chunk_lengths.iter().sum();
            self.avgdl = total_len as f32 / self.num_chunks as f32;
        }
    }

    /// Search calculating the ratio of query terms found (0.0 to 1.0)
    pub fn search_overlap(&self, query: &str) -> HashMap<u32, f32> {
        let tokens: Vec<String> = query.unicode_words()
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() >= 4) // Filter stop words (< 4 chars)
            .filter(|w| !w.chars().all(char::is_numeric))
            .collect();

        if tokens.is_empty() {
            return HashMap::new();
        }

        let mut doc_hits: HashMap<u32, u32> = HashMap::new();
        let unique_tokens_count = tokens.len() as f32;

        for term in &tokens {
            if let Some(postings) = self.inverted_index.get(term) {
                for &(doc_id, _) in postings {
                    *doc_hits.entry(doc_id).or_insert(0) += 1;
                }
            }
        }

        let mut results = HashMap::new();
        for (doc_id, hits) in doc_hits {
            results.insert(doc_id, hits as f32 / unique_tokens_count);
        }
        results
    }

    /// Search using BM25 scoring
    pub fn search(&self, query: &str, k: usize) -> Vec<(u32, f32)> {
        let tokens = Self::tokenize(query);
        let mut scores: HashMap<u32, f32> = HashMap::new();

        let k1 = 1.2;
        let b = 0.75;

        for term in tokens {
            if let Some(postings) = self.inverted_index.get(&term) {
                // IDF
                let doc_freq = postings.len() as f32;
                let idf = ((self.num_chunks as f32 - doc_freq + 0.5) / (doc_freq + 0.5) + 1.0).ln();

                for &(doc_id, freq) in postings {
                    let doc_len = self.chunk_lengths[doc_id as usize] as f32;
                    let tf = freq as f32;
                    
                    let numerator = tf * (k1 + 1.0);
                    let denominator = tf + k1 * (1.0 - b + b * (doc_len / self.avgdl));
                    
                    let score = idf * (numerator / denominator);
                    *scores.entry(doc_id).or_insert(0.0) += score;
                }
            }
        }

        let mut results: Vec<_> = scores.into_iter().collect();
        // Sort by score descending
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(k);
        results
    }
}
