# Tools Directory

This directory contains utility scripts for document extraction and processing.

## 📄 Available Tools

### `extract_smart.py`

Fast PDF extraction using PyMuPDF with intelligent cleaning.

**Features**:
- Native PDF text extraction (~0.15s per PDF)
- Automatic header/footer detection and removal
- Repeated line filtering (page numbers, watermarks)
- Recursive directory scanning
- JSONL output format

**Usage**:
```bash
python tools/extract_smart.py <pdf_directory> <output.jsonl>
```

**Example**:
```bash
# Extract all PDFs from a directory (including subdirectories)
python tools/extract_smart.py my_documents/ pdf-segments.jsonl

# Then build the index
.\target\release\lemantiq.exe build-json pdf-segments.jsonl index.lemantiq
```

**Output Format**:
```json
{"path": "document.pdf", "page": 1, "type": "text", "text": "..."}
{"path": "subfolder/other.pdf", "page": 1, "type": "text", "text": "..."}
```

**Performance**:
- ~0.15s per PDF (native text)
- Processes 400+ PDFs per minute
- Memory efficient (streaming output)

**Requirements**:
```bash
pip install pymupdf
```

## 🔧 Advanced Usage

### Batch Processing

```bash
# Process multiple directories
python tools/extract_smart.py folder1/ output1.jsonl
python tools/extract_smart.py folder2/ output2.jsonl

# Combine outputs
cat output1.jsonl output2.jsonl > combined.jsonl

# Build index
.\target\release\lemantiq.exe build-json combined.jsonl index.lemantiq
```

### Progress Monitoring

The script displays progress every 50 PDFs:
```
📁 Dossier: my_documents/
📄 PDFs trouvés: 523
💾 Sortie: pdf-segments.jsonl
🚀 Mode: PyMuPDF + nettoyage intelligent

✅ 50/523 PDFs traités
✅ 100/523 PDFs traités
...
```

### Error Handling

Corrupted or unreadable PDFs are skipped with an error message:
```
❌ [45/523] corrupted.pdf: Impossible d'ouvrir le PDF: ...
```

Processing continues for remaining files.

## 📝 Notes

### Supported Formats

- **PDF**: Native text extraction (no OCR)
- **Scanned PDFs**: Not supported (requires OCR)

### Directory Structure

The script preserves directory structure in output paths:
```
Input:
  documents/
    legal/contract.pdf
    finance/report.pdf

Output JSONL:
  {"path": "legal/contract.pdf", ...}
  {"path": "finance/report.pdf", ...}
```

### Cleaning Rules

**Removed**:
- Lines < 15 characters
- Page numbers (e.g., "Page 5", "5/10")
- Headers/footers (repeated on 3+ pages)
- Watermarks (e.g., "CONFIDENTIAL", "UNCLASSIFIED")

**Preserved**:
- Main document content
- Paragraph structure
- Reading order (top-to-bottom, left-to-right)

## 🐛 Troubleshooting

### "ModuleNotFoundError: No module named 'fitz'"

**Solution**:
```bash
pip install pymupdf
```

### "Permission denied" errors

**Solution**:
- Check file permissions
- Close PDFs in other applications
- Run with appropriate permissions

### Empty output file

**Possible causes**:
- No PDFs found in directory
- All PDFs are scanned (no native text)
- All text was filtered out by cleaning rules

**Solution**:
- Verify PDF directory contains `.pdf` files
- Check if PDFs contain selectable text
- Review cleaning rules if too aggressive

## 🔗 See Also

- [INSTALLATION.md](../INSTALLATION.md): Setup instructions
- [README.md](../README.md): Main documentation
- [HYBRID_SEARCH.md](../HYBRID_SEARCH.md): Search features
