# Installation Guide - Lemantiq v1.0 (LanceDB)

Instructions pour installer Lemantiq sur votre machine.

## 📋 Prérequis

### Requis
- **Rust 1.70+**: [rustup.rs](https://rustup.rs/)
- **Git**: [git-scm.com](https://git-scm.com/)

### Modèles IA
Le moteur nécessite les fichiers `tokenizer.json` et `model.q8.onnx` dans `onnx/multilingual/`.
Si ces dossiers sont manquants, vous pouvez les télécharger depuis HuggingFace (Modèle `sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2`).

## 🚀 Installation & Compilation (Windows)

### 1. Cloner le dépôt
```bash
git clone https://github.com/lemantiq/lemantiq.git
cd lemantiq
```

### 2. Compilation Release (Optimisée pour la recherche)
```powershell
# Le mode release est CRUCIAL pour les performances du modèle d'IA
cargo build --release --features multilingual
```

### 3. Exécution
Faites une recherche sémantique :
```powershell
.\target\release\lemantiq.exe sync <VOS_DOCS> <MON_INDEX>
.\target\release\lemantiq.exe search "ma question" <MON_INDEX>
```

## 🖥️ Plateformes

### Windows (MSVC)
Nécessite les **Build Tools for Visual Studio** (C++).
Si vous rencontrez des erreurs de linking `LNK2038`, assurez-vous d'utiliser une version patchée de `esaxx-rs` (déjà incluse dans le dossier `patches/`).

### Linux & macOS
Supporté nativement via `cargo build`.

---

Pour toute question, consultez le **README.md**.
