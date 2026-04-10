pub mod bin384;
pub mod chunk;
pub mod embedding;
pub mod embed;
pub mod search;
pub mod segment; 
pub mod index;
pub mod smart_chunk;
pub mod clean;
pub mod quality;
pub mod bm25;
pub mod pdf_extract;
pub mod docx_extract;
pub mod xlsx_extract;
pub mod pptx_extract;
pub mod md_extract;
pub mod csv_extract;
pub mod html_extract;
pub mod email_extract;
pub mod data_extract;
pub mod watcher;
pub mod storage;
pub mod config;

pub use embedding::Embedding;
pub use index::{
    build_index, check_index, DeltaEntry, append_delta, consolidate_index, 
    import_pdf, import_docx, import_xlsx, import_txt, 
    import_pptx, import_md, import_csv, import_html, import_email, import_data,
    sync_directories, clean_windows_path
};
pub use search::{search, SearchResult, LoadedIndex};
pub use smart_chunk::SmartOptions;