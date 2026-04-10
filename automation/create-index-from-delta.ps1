# Script pour créer un index principal à partir du delta
# Utile quand on a seulement un fichier .delta sans index principal

$indexPath = "C:\Users\xxx\Downloads\Andeks-v1\corpus-index.lemantiq"
$deltaPath = "$indexPath.delta"
$lemantiqExe = "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe"

Write-Host "=== Création d'index principal depuis delta ===" -ForegroundColor Cyan
Write-Host ""

# Vérifier que le delta existe
if (!(Test-Path $deltaPath)) {
    Write-Host "❌ Fichier delta introuvable : $deltaPath" -ForegroundColor Red
    exit 1
}

Write-Host "✅ Fichier delta trouvé" -ForegroundColor Green
Write-Host ""

# Créer un index vide
Write-Host "📝 Création d'un index vide..." -ForegroundColor Yellow

# On va créer un index minimal en Rust
# Pour cela, on crée un fichier JSONL vide temporaire
$tempJsonl = [System.IO.Path]::GetTempFileName()
"" | Out-File -FilePath $tempJsonl -Encoding UTF8

# Créer l'index vide
& $lemantiqExe index $tempJsonl $indexPath 2>&1 | Out-Null

# Supprimer le fichier temporaire
Remove-Item $tempJsonl -Force

if (Test-Path $indexPath) {
    Write-Host "✅ Index vide créé" -ForegroundColor Green
}
else {
    Write-Host "❌ Échec de création de l'index vide" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "🔄 Consolidation du delta..." -ForegroundColor Yellow
Write-Host ""

# Consolider
& $lemantiqExe consolidate $indexPath

Write-Host ""
Write-Host "✅ Index principal créé avec succès !" -ForegroundColor Green
Write-Host ""

# Vérifier
Write-Host "📊 Vérification de l'index :" -ForegroundColor Cyan
& $lemantiqExe check $indexPath

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host "✅ Terminé ! L'index principal est maintenant disponible." -ForegroundColor Green
Write-Host "   Vous pouvez maintenant recharger l'index dans la GUI." -ForegroundColor White
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
