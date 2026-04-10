# insert-auto.ps1
# Wrapper intelligent pour lemantiq insert qui gère les chemins complexes (espaces, accents, URI)

param(
    [Parameter(Mandatory = $true)]
    [string]$file,
    
    [string]$index = "index.lemantiq"
)

# 1. Nettoyage du chemin
# Décodage URI (ex: %20 -> espace)
$clean = [System.Uri]::UnescapeDataString($file)

# Suppression du préfixe file:/// si présent
$clean = $clean -replace '^file:///', ''

# Normalisation des slashes (Windows backslash)
$clean = $clean -replace '/', '\'

# Suppression des quotes superflues
$clean = $clean.Trim('"').Trim("'")

# 2. Vérification
if (!(Test-Path -LiteralPath $clean)) {
    Write-Error "❌ Fichier introuvable : $clean"
    exit 1
}

# Récupération du chemin absolu pour éviter toute ambiguïté
$absPath = (Resolve-Path -LiteralPath $clean).Path

Write-Host "📄 Insertion de : $absPath"

# 3. Exécution avec quotes forcées pour le binaire
& .\target\release\lemantiq.exe insert "$absPath" $index

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Succès"
}
else {
    Write-Error "❌ Échec de l'insertion"
}
