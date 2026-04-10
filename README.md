# Lemantiq - Local & Multilingual Hybrid Search Platform (v1)

**Lemantiq** is a high-precision search engine designed to index and retrieve relevant documents (PDF, DOCX, XLSX, TXT, PPTX, Markdown, Emails, JSON/YAML, etc.) with the power of AI, all **100% offline**.

---

## 🚀 "Elite" Features

### 1. "Query Routing" Architecture (Hybrid v1.0)
Specially designed to eliminate destructive score merging (RRF), this architecture guarantees the primacy of meaning:
*   **Immaculate Semantic (AI)**: Understands deep meaning with `multilingual-e5-small`. The percentage score (`%`) reflects pure normalized cosine or L2 distance, guaranteeing perfect AI ranking.
*   **Lexical Bypass (Sniper OOV)**: If an exact phrase or acronym is detected (Out-Of-Vocabulary), a SQL query isolates the document and pushes it to the top with the special `✓ Exact Lexical` badge, without ever polluting the semantic mathematical scale.
*   **Table & Snippet Sanitizer**: Total preservation of logical formatting (Excel tables, bulleted lists) directly in the displayed results.

### 2. Multilingual Excellence
Powered by E5 technology, Lemantiq speaks your language:
*   **Agnostic**: Native support for French, Polish, English, Spanish and 90+ other languages.
*   **Optimized**: Use of `passage:` and `query:` prefixes to maximize vector result relevance.

### 3. native Slint Premium Interface
A fluid and modern user experience in Rust:
*   **Flash Onboarding**: Simple start by source folder selection.
*   **Persistent Memory**: The app remembers your workspace between launches.
*   **Auto-Adaptive Layout**: Results stretch intelligently to cleanly display large tables or lists.

## 📂 Supported Formats
*   **PDF**: High-fidelity extraction via Pdfium.
*   **Office (DOCX, XLSX, PPTX)**: Full support for Word, Excel, and PowerPoint.
*   **Documentation (MD, HTML)**: Indexing of Markdown and Web content.
*   **Communication (EML, MSG)**: High-precision search in your email archives (Standard & Outlook).
*   **Data (CSV, JSON, YAML)**: Structured processing of data and configuration files.
*   **TXT**: Ultra-fast processing of plain text files.

## 🛠 Installation & Compilation

```powershell
# Prerequisites: Visual Studio Build Tools (Windows)

# Compile and run the graphical interface:
cargo run --release --features multilingual --bin lemantiq-gui
```

## 🔒 Privacy & Security
*   **100% Local**: Zero cloud. Your documents and vectors never leave your machine.
*   **Zero Tracking**: No telemetry.
*   **Performance**: ACID storage (LanceDB) for maximum data robustness.

---
*Lemantiq - Your knowledge, your machine, your freedom.*