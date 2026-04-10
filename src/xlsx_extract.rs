use anyhow::Result;
use std::path::Path;
use calamine::{Reader, open_workbook, Xlsx};

pub struct XlsxExtractor;

impl XlsxExtractor {
    pub fn new() -> Result<Self> {
        Ok(XlsxExtractor)
    }

    pub fn extract<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        let path = path.as_ref();
        let mut workbook: Xlsx<_> = open_workbook(path)?;
        
        let mut text = String::new();
        
        // Iterate through all sheets
        for sheet_name in workbook.sheet_names().to_vec() {
            text.push_str(&format!("Sheet: {}\n", sheet_name));
            
            if let Ok(range) = workbook.worksheet_range(&sheet_name) {
                for row in range.rows() {
                    let row_text: Vec<String> = row.iter()
                        .map(|cell| cell.to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    
                    if !row_text.is_empty() {
                        text.push_str(&row_text.join(" | "));
                        text.push('\n');
                    }
                }
            }
            text.push('\n');
        }
        
        Ok(text)
    }
}
