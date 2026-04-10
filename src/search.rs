use anyhow::Result;
use std::path::Path;
use serde::{Serialize, Deserialize};
use crate::storage::LanceStorage;
use crate::index::clean_windows_path;
use unicode_segmentation::UnicodeSegmentation;
use lancedb::query::{ExecutableQuery, QueryBase};
use arrow_array::{StringArray, Array};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SearchResult {
    pub score: f32,
    pub document: String,
    pub snippet: String,
}

pub struct LoadedIndex {
    pub storage: LanceStorage,
    pub deleted_docs: std::collections::HashSet<String>, // Maintained for API compatibility
}

impl LoadedIndex {
    pub fn load(path: &Path) -> Result<Self> {
        let storage = LanceStorage::new(path)?;
        // Essayer de créer l'index FTS s'il n'existe pas déjà
        storage.create_fts_index().ok(); 
        
        Ok(Self { 
            storage,
            deleted_docs: std::collections::HashSet::new(),
        })
    }

    pub fn search(&self, query_vec: &[f32; 384], k: usize) -> Vec<SearchResult> {
        let results = self.storage.search(query_vec, k * 2).unwrap_or_default();
        
        results.into_iter()
            .map(|(doc, chunk, score)| {
                SearchResult {
                    score,
                    document: clean_windows_path(&doc),
                    snippet: if chunk.len() > 300 {
                        chunk.chars().take(297).collect::<String>() + "..."
                    } else {
                        chunk
                    },
                }
            })
            .take(k)
            .collect()
    }

    pub fn search_hybrid(&self, query_vec: &[f32; 384], query_text: &str, k: usize) -> Vec<SearchResult> {
        let mut final_results: Vec<SearchResult> = Vec::new();
        let mut seen_chunks: std::collections::HashSet<String> = std::collections::HashSet::new();
        
        // 1. DÉTECTION LEXICALE STRICTE (Query Routing / Bypass)
        // On cherche la phrase exacte. Si on la trouve, on bypass l'IA (nom propre, ref facture...).
        let query_cleaned = query_text.trim();
        
        if query_cleaned.len() > 3 {
             let filter = format!("chunk LIKE '%{}%'", query_cleaned.replace("'", "''"));
             let rt = &self.storage.rt;
             
             if let Ok(mut res_stream) = rt.block_on(async { 
                 self.storage.table.query().only_if(filter).limit(3).execute().await 
             }) {
                 use futures::StreamExt;
                 rt.block_on(async {
                    while let Some(batch_res) = res_stream.next().await {
                        if let Ok(batch) = batch_res {
                            let doc_col = batch.column_by_name("doc").unwrap().as_any().downcast_ref::<arrow_array::StringArray>().unwrap();
                            let chunk_col = batch.column_by_name("chunk").unwrap().as_any().downcast_ref::<arrow_array::StringArray>().unwrap();
                            
                            for i in 0..batch.num_rows() {
                                let doc = clean_windows_path(&doc_col.value(i).to_string());
                                let snippet = chunk_col.value(i).to_string();
                                
                                // Validation insensible à la casse de la présence exacte
                                if snippet.to_lowercase().contains(&query_cleaned.to_lowercase()) {
                                    let key = format!("{}|||{}", doc, snippet);
                                    if !seen_chunks.contains(&key) {
                                        seen_chunks.insert(key);
                                        // Score spécial négatif pour signaler "Match Exact" à la GUI sans casser l'échelle IA
                                        final_results.push(SearchResult {
                                            score: -1.0, 
                                            document: doc,
                                            snippet,
                                        });
                                    }
                                }
                            }
                        }
                    }
                 });
             }
        }

        // 2. RECHERCHE SÉMANTIQUE PURE (Immaculée)
        // L'IA est interrogée normalement.
        let mut semantic_results = self.search(query_vec, k);
        
        // --- Normalisation Cosmétique des Scores IA ---
        // LanceDB retourne souvent des distances > 1.0 (L2 brut), ce qui force la GUI à afficher 0.00%.
        // On mappe dynamiquement les distances d'un lot entre 0.05 (95% GUI) et 0.60 (40% GUI).
        // L'ordre et l'écart proportionnel de l'IA (la primauté) sont absolument conservés.
        if !semantic_results.is_empty() {
            let min_d = semantic_results.first().unwrap().score;
            let max_d = semantic_results.last().unwrap().score;
            let range = (max_d - min_d).max(0.0001);
            
            for res in &mut semantic_results {
                let ratio = (res.score - min_d) / range;
                res.score = 0.05 + (ratio * 0.55);
            }
        }

        for res in semantic_results {
            let key = format!("{}|||{}", res.document, res.snippet);
            if !seen_chunks.contains(&key) {
                seen_chunks.insert(key);
                final_results.push(res);
            }
        }

        // 3. TABLE SANITIZER ET RETOUR
        final_results.into_iter().take(k).map(|res| {
            let full_text = res.snippet;
            
            // --- TABLE SANITIZER logic ---
            let lines: Vec<&str> = full_text.lines().collect();
            let mut sanitized_snippet = String::new();
            for (i, line) in lines.iter().enumerate() {
                let trimmed = line.trim();
                if trimmed.is_empty() { continue; }
                if trimmed.len() < 25 && i < lines.len() - 1 && lines[i+1].trim().len() < 25 {
                    sanitized_snippet.push_str(trimmed);
                    sanitized_snippet.push_str(" ");
                } else {
                    sanitized_snippet.push_str(trimmed);
                    sanitized_snippet.push_str("\n");
                }
            }
            sanitized_snippet = sanitized_snippet.trim().to_string();

            SearchResult {
                score: res.score, // Immutable (maintenant mappée pour la GUI ou à -1.0 pour le Lexical)
                document: res.document,
                snippet: if sanitized_snippet.chars().count() > 800 {
                     sanitized_snippet.chars().take(797).collect::<String>() + "..."
                } else {
                    sanitized_snippet
                },
            }
        }).collect()
    }
}

pub fn search(query: &[f32; 384], index_path: &Path, k: usize) -> Result<Vec<SearchResult>> {
    let loaded = LoadedIndex::load(index_path)?;
    Ok(loaded.search(query, k))
}

#[cfg(feature = "multilingual")]
pub fn search_rescored(query: &[f32; 384], index_path: &Path, k: usize) -> Result<Vec<SearchResult>> {
    search(query, index_path, k)
}

#[cfg(not(feature = "multilingual"))]
pub fn search_rescored(query: &[f32; 384], index_path: &Path, k: usize) -> Result<Vec<SearchResult>> {
    anyhow::bail!("Requires multilingual feature")
}
