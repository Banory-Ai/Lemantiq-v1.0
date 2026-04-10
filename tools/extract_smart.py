#!/usr/bin/env python3
"""
Extracteur PyMuPDF + nettoyage intelligent (style Docling) - Version optimisée
Usage: python tools\extract_smart.py <dossier_pdf> <sortie.jsonl>

Combine:
- Vitesse de PyMuPDF (~0.15s/PDF)
- Qualité de nettoyage de Docling (headers, footers, répétitions)
"""

import fitz  # PyMuPDF
import json
import pathlib
import sys
import re
from collections import Counter

# ===== Regex de nettoyage (alignées avec clean.rs) =====
HDR_FTR = re.compile(
    r"(?i)page\s+\d+|\d+\s*/\s*\d+|confidential|unclassified|^.{0,15}$"
)

def clean_line(line: str) -> bool:
    """Retourne True si la ligne doit être gardée"""
    stripped = line.strip()
    if not stripped:
        return False
    if HDR_FTR.search(stripped):
        return False
    return True

def extract_pdf_smart(pdf_path: pathlib.Path) -> list:
    """
    Extrait le texte d'un PDF avec structure préservée et nettoyage intelligent
    
    Args:
        pdf_path: Chemin vers le PDF
    
    Returns:
        Liste de dict {path, page, type, text}
    """
    results = []
    
    try:
        doc = fitz.open(pdf_path)
    except Exception as e:
        raise Exception(f"Impossible d'ouvrir le PDF: {e}")
    
    # Première passe: collecter toutes les lignes pour détecter les répétitions
    all_lines = []
    page_texts = []
    
    for page in doc:
        try:
            # Extraction par blocs pour préserver l'ordre de lecture
            blocks = page.get_text("blocks")  # (x0, y0, x1, y1, text, block_no, block_type)
            
            # Tri: top → bottom, left → right
            blocks.sort(key=lambda b: (b[1], b[0]))
            
            # Extraire le texte de chaque bloc
            page_lines = []
            for block in blocks:
                block_text = block[4].strip()
                if block_text:
                    lines = block_text.splitlines()
                    page_lines.extend(lines)
                    all_lines.extend(ln.strip() for ln in lines if ln.strip())
            
            page_texts.append(page_lines)
        except Exception as e:
            # Page corrompue, on continue
            page_texts.append([])
            continue
    
    # Détecter les lignes répétées (headers/footers)
    freq = Counter(all_lines)
    repeated = {
        ln for ln, count in freq.items() 
        if count >= 3 and len(ln) < 80 and ln.strip()
    }
    
    # Deuxième passe: construire les résultats nettoyés
    for page_num, page_lines in enumerate(page_texts, 1):
        # Nettoyer les lignes
        cleaned_lines = [
            ln for ln in page_lines
            if clean_line(ln) and ln.strip() not in repeated
        ]
        
        if cleaned_lines:
            full_text = "\n".join(cleaned_lines).strip()
            if full_text:
                results.append({
                    "path": pdf_path.name,
                    "page": page_num,
                    "type": "text",
                    "text": full_text
                })
    
    doc.close()
    return results

def main():
    if len(sys.argv) != 3:
        print("Usage: python extract_smart.py <dossier_pdf> <sortie.jsonl>", file=sys.stderr)
        sys.exit(1)
    
    src_dir = pathlib.Path(sys.argv[1]).resolve()
    out_file = pathlib.Path(sys.argv[2])
    
    if not src_dir.exists():
        print(f"❌ Dossier introuvable: {src_dir}", file=sys.stderr)
        sys.exit(1)
    
    # Collecter tous les PDFs
    pdf_files = list(src_dir.rglob("*.pdf"))
    print(f"📁 Dossier: {src_dir}", file=sys.stderr)
    print(f"📄 PDFs trouvés: {len(pdf_files)}", file=sys.stderr)
    print(f"💾 Sortie: {out_file}", file=sys.stderr)
    print(f"🚀 Mode: PyMuPDF + nettoyage intelligent", file=sys.stderr)
    print("", file=sys.stderr)
    
    processed = 0
    errors = 0
    
    with out_file.open("w", encoding="utf-8") as fout:
        for idx, pdf_path in enumerate(pdf_files, 1):
            try:
                # Extraire avec nettoyage
                records = extract_pdf_smart(pdf_path)
                
                # Écrire dans le fichier de sortie
                for rec in records:
                    # Chemin relatif au dossier source
                    rec["path"] = str(pdf_path.relative_to(src_dir))
                    fout.write(json.dumps(rec, ensure_ascii=False) + "\n")
                
                processed += 1
                
                # Afficher la progression tous les 50 PDFs
                if processed % 50 == 0:
                    print(f"✅ {processed}/{len(pdf_files)} PDFs traités", file=sys.stderr, flush=True)
                
            except KeyboardInterrupt:
                print(f"\n⚠️  Interruption utilisateur à {processed}/{len(pdf_files)}", file=sys.stderr)
                break
            except Exception as e:
                errors += 1
                print(f"❌ [{idx}/{len(pdf_files)}] {pdf_path.name}: {str(e)[:100]}", file=sys.stderr, flush=True)
                continue
    
    print("", file=sys.stderr)
    print(f"🎉 Terminé!", file=sys.stderr)
    print(f"   ✅ Traités: {processed}/{len(pdf_files)}", file=sys.stderr)
    print(f"   ⚠️  Erreurs: {errors}", file=sys.stderr)
    print(f"   💾 Sortie: {out_file}", file=sys.stderr)

if __name__ == "__main__":
    main()
