#[cfg(feature = "multilingual")]
pub mod multilm {
    use anyhow::Result;
    use ort::session::Session;
    use ort::value::Tensor;
    // ndarray::Axis not needed - using manual mean pooling
    use tokenizers::Tokenizer;
    use std::path::PathBuf;

    use std::sync::Mutex;

    lazy_static::lazy_static! {
        static ref TOKENIZER: Tokenizer = {
            let bytes = include_bytes!("../onnx/multilingual/tokenizer.json");
            Tokenizer::from_bytes(bytes).expect("tokenizer")
        };

        static ref SESSION: Mutex<Session> = Mutex::new({
            let bytes = include_bytes!("../onnx/multilingual/model.q8.onnx");
            let builder = Session::builder().unwrap();
            
            #[cfg(feature = "gpu")]
            let builder = builder.with_execution_providers([
                ort::execution_providers::DirectMLExecutionProvider::default().build()
            ]).unwrap();

            builder.commit_from_memory(bytes).unwrap()
        });
    }

    pub fn embed(text: &str) -> Result<[f32; 384]> {
        let encoding = TOKENIZER.encode(text, true)
            .map_err(|e| anyhow::anyhow!("tokenization failed: {}", e))?;
        let ids: Vec<i64> = encoding.get_ids().iter().map(|&x| x as i64).collect();
        let len = ids.len();

        // Create owned vectors for ort 2.0
        let mask_vec: Vec<i64> = vec![1; len];
        let type_vec: Vec<i64> = vec![0; len];

        // Create tensors using ort 2.0 API
        let ids_tensor = Tensor::from_array(([1usize, len], ids))?;
        let mask_tensor = Tensor::from_array(([1usize, len], mask_vec))?;
        let type_tensor = Tensor::from_array(([1usize, len], type_vec))?;

        // Run inference - lock the session
        let mut session = SESSION.lock().map_err(|e| anyhow::anyhow!("Failed to lock session: {}", e))?;
        let outputs = session.run(ort::inputs![
            "input_ids" => ids_tensor,
            "attention_mask" => mask_tensor,
            "token_type_ids" => type_tensor,
        ])?;
        
        // Extract output using try_extract_array (ort 2.0 API)
        let embeddings = outputs[0].try_extract_array::<f32>()?;
        
        // Manual mean pooling to avoid ndarray version conflicts with Axis
        let shape = embeddings.shape();
        // Assuming shape is [batch_size, seq_len, hidden_size]
        // We expect batch_size = 1
        let seq_len = shape[1];
        let hidden_size = shape[2];
        
        let data = embeddings.as_slice()
            .ok_or_else(|| anyhow::anyhow!("Failed to get tensor data as slice"))?;
            
        let mut pooled = vec![0.0f32; hidden_size];
        
        for i in 0..seq_len {
            let offset = i * hidden_size;
            for j in 0..hidden_size {
                pooled[j] += data[offset + j];
            }
        }
        
        for val in &mut pooled {
            *val /= seq_len as f32;
        }
        
        assert_eq!(pooled.len(), 384);
        
        let mut out = [0.0; 384];
        out.copy_from_slice(&pooled);
        Ok(out)
    }
}

#[cfg(feature = "multilingual")]
pub use multilm::embed;

#[cfg(not(feature = "multilingual"))]
pub fn embed(_text: &str) -> anyhow::Result<[f32; 384]> {
    anyhow::bail!("multilingual feature not enabled. Re-build with --features multilingual")
}