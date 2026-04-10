use anyhow::Result;
use std::sync::Arc;
use std::path::Path;

use lancedb::{connect, Connection, Table};
use lancedb::query::{QueryBase, ExecutableQuery};
use arrow_array::{
    RecordBatch,
    StringArray,
    FixedSizeListArray,
    Float32Array,
    Array,
};
use arrow_schema::{Schema, Field, DataType};


pub struct LanceStorage {
    pub rt: tokio::runtime::Runtime,
    _db: Connection,
    pub table: Table,
}

impl LanceStorage {
    /// Ouvre ou crée la base LanceDB dans le dossier donné, avec la table "chunks".
    pub fn new(db_path: &Path) -> Result<Self> {
        let rt = tokio::runtime::Runtime::new()?;
        let (db, table) = rt.block_on(async {
            // L'URI est un dossier local pour lancedb en mode embarqué
            let uri = db_path.to_string_lossy().to_string();
            println!("📂 Opening LanceDB storage at: {}", uri);
            let db = connect(&uri).execute().await?;

            let table_names = db.table_names().execute().await?;
            let table = if !table_names.contains(&"chunks".to_string()) {
                // Créer la table vide si elle n'existe pas
                let schema = Arc::new(Self::schema());
                let empty_batches = vec![RecordBatch::new_empty(schema)];
                let batches = Box::new(arrow_array::RecordBatchIterator::new(
                    empty_batches.into_iter().map(Ok),
                    Arc::new(Self::schema())
                ));
                db.create_table("chunks", batches)
                    .execute()
                    .await?
            } else {
                db.open_table("chunks").execute().await?
            };

            Ok::<_, anyhow::Error>((db, table))
        })?;
        
        Ok(Self { rt, _db: db, table })
    }

    /// Définition stricte du schéma Arrow pour la table de chunks
    fn schema() -> Schema {
        Schema::new(vec![
            Field::new("doc", DataType::Utf8, false),
            Field::new("chunk", DataType::Utf8, false),
            Field::new(
                "vector",
                DataType::FixedSizeList(Arc::new(Field::new("item", DataType::Float32, true)), 384),
                false,
            ),
        ])
    }

    /// Insère un lot de chunks vectorisés.
    pub fn insert_batch(&self, docs: Vec<String>, texts: Vec<String>, vectors: Vec<Vec<f32>>) -> Result<()> {
        if docs.is_empty() { return Ok(()); }
        
        self.rt.block_on(async {
            let _num_rows = docs.len();
            
            // 1. Array de chemins (doc)
            let doc_array = Arc::new(StringArray::from(docs)) as Arc<dyn arrow_array::Array>;
            
            // 2. Array de textes (chunk)
            let chunk_array = Arc::new(StringArray::from(texts)) as Arc<dyn arrow_array::Array>;
            
            // 3. Array de vecteurs (FixedSizeList)
            let flat_vector: Vec<f32> = vectors.into_iter().flatten().collect();
            let float_array = Float32Array::from(flat_vector);
            let field = Arc::new(Field::new("item", DataType::Float32, true));
            let vector_array = Arc::new(FixedSizeListArray::try_new(
                field,
                384,
                Arc::new(float_array),
                None
            )?) as Arc<dyn arrow_array::Array>;

            let schema = Arc::new(Self::schema());
            let batch = RecordBatch::try_new(schema.clone(), vec![doc_array, chunk_array, vector_array])?;

            let batches = Box::new(arrow_array::RecordBatchIterator::new(
                vec![Ok(batch)],
                schema
            ));

            self.table.add(batches).execute().await?;
            Ok(())
        })
    }

    /// Supprime logiciellement tous les chunks associés à un document donné
    pub fn delete_doc(&self, doc_path: &str) -> Result<()> {
        self.rt.block_on(async {
            // Protéger les quotes simples et doubles (au besoin, remplacer / nettoyer)
            let safe_doc = doc_path.replace("'", "''");
            self.table.delete(format!("doc = '{}'", safe_doc).as_str()).await?;
            Ok(())
        })
    }

    /// Récupère la liste de tous les documents uniques dans la table pour la synchronisation
    pub fn get_all_docs(&self) -> Result<std::collections::HashSet<String>> {
        self.rt.block_on(async {
            let mut docs = std::collections::HashSet::new();
            // On fait un scan de la colonne 'doc' avec une requête vide
            let mut result = self.table.query().select(lancedb::query::Select::Columns(vec!["doc".to_string()])).execute().await?;
            use futures::StreamExt;
            while let Some(batch) = result.next().await {
                let batch = batch?;
                if let Some(doc_col) = batch.column_by_name("doc") {
                    if let Some(string_array) = doc_col.as_any().downcast_ref::<StringArray>() {
                        for i in 0..string_array.len() {
                            if !string_array.is_null(i) {
                                docs.insert(string_array.value(i).to_string());
                            }
                        }
                    }
                }
            }
            Ok(docs)
        })
    }

    /// Recherche Sémantique (Vectorielle Pure) sur LanceDB
    pub fn search(&self, query_vec: &[f32], k: usize) -> Result<Vec<(String, String, f32)>> {
        self.rt.block_on(async {
            let mut result = self.table.query()
                .nearest_to(query_vec)?
                .limit(k)
                .execute()
                .await?;
            
            let mut best_results = Vec::new();
            use futures::StreamExt;
            
            while let Some(batch_res) = result.next().await {
                let batch = batch_res?;
                
                let doc_col = batch.column_by_name("doc").unwrap().as_any().downcast_ref::<StringArray>().unwrap();
                let chunk_col = batch.column_by_name("chunk").unwrap().as_any().downcast_ref::<StringArray>().unwrap();
                let score_col = batch.column_by_name("_distance").unwrap().as_any().downcast_ref::<Float32Array>().unwrap();

                for i in 0..batch.num_rows() {
                    best_results.push((
                        doc_col.value(i).to_string(), 
                        chunk_col.value(i).to_string(), 
                        score_col.value(i)
                    ));
                }
            }
            Ok(best_results)
        })
    }

    pub fn create_fts_index(&self) -> Result<()> {
        // Le FTS natif n'est pas dispo dans cette version du SDK
        // On utilise l'index BM25 local à la place
        Ok(())
    }

    pub fn count_rows(&self) -> Result<usize> {
        self.rt.block_on(async {
            Ok(self.table.count_rows(None::<String>).await?)
        })
    }
}
