# REPL minimal pour lemantiq search
# Utilise la commande native 'repl' ajoutée à Lemantiq pour garder l'index en mémoire.

param(
    [switch]$Hybrid,
    [int]$K = 3
)

$index = "index.lemantiq"
$lemantiq = ".\target\release\lemantiq.exe"

if (-not (Test-Path $lemantiq)) {
    Write-Error "Executable introuvable : $lemantiq"
    exit 1
}

if (-not (Test-Path $index)) {
    Write-Error "Index introuvable : $index"
    exit 1
}

Write-Host ">>> Demarrage du REPL Lemantiq..."
Write-Host ">>> L'index sera charge une seule fois en memoire."

if ($Hybrid) {
    Write-Host ">>> Mode: Hybride (Semantique + Mots-cles)" -ForegroundColor Green
    & $lemantiq repl $index --k=$K --hybrid
} else {
    Write-Host ">>> Mode: Semantique pur" -ForegroundColor Cyan
    & $lemantiq repl $index --k=$K
}
