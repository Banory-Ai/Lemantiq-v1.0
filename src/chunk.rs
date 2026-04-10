#[derive(Debug, Clone)]
pub struct Chunk {
    pub path: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub text: String,
}