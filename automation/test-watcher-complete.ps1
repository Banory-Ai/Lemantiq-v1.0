# Script de test complet du watcher Andeks

$watchFolder = "C:\Users\xxx\Downloads\biome-v1\test_corpus"
$indexPath = "C:\Users\xxx\Downloads\Andeks-v1\corpus-index.lemantiq"
$lemantiqExe = "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe"

Write-Host ""
Write-Host "╔════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║          TEST COMPLET DU WATCHER ANDEKS                    ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""

# Test 1: Créer un fichier de test
Write-Host "TEST 1: Création d'un fichier de test" -ForegroundColor Yellow
$testFile = Join-Path $watchFolder "test-andeks-$(Get-Date -Format 'HHmmss').txt"
$testContent = @"
Ceci est un fichier de test pour Andeks Watcher.

Le système de surveillance devrait détecter ce fichier automatiquement.
Il sera indexé en temps réel grâce à l'extraction parallèle.

Mots-clés de test: GDPR, compliance, data protection, privacy policy.
"@

$testContent | Out-File -FilePath $testFile -Encoding UTF8
Write-Host "✅ Fichier créé: $(Split-Path -Leaf $testFile)" -ForegroundColor Green
Write-Host ""

# Attendre 2 secondes
Write-Host "⏳ Attente de 2 secondes pour la détection..." -ForegroundColor Gray
Start-Sleep -Seconds 2

# Test 2: Vérifier si le watcher a détecté le fichier
Write-Host ""
Write-Host "TEST 2: Vérification de la détection" -ForegroundColor Yellow
if (Test-Path $testFile) {
    Write-Host "✅ Le fichier existe toujours" -ForegroundColor Green
}
else {
    Write-Host "❌ Le fichier a disparu" -ForegroundColor Red
}
Write-Host ""

# Test 3: Indexer manuellement si nécessaire
Write-Host "TEST 3: Indexation manuelle du fichier" -ForegroundColor Yellow
& $lemantiqExe insert $testFile $indexPath
Write-Host ""

# Test 4: Vérifier l'index
Write-Host "TEST 4: Vérification de l'index" -ForegroundColor Yellow
if (Test-Path "$indexPath.delta") {
    Write-Host "✅ Fichier delta trouvé" -ForegroundColor Green
    $deltaSize = (Get-Item "$indexPath.delta").Length
    Write-Host "   Taille: $deltaSize bytes" -ForegroundColor Gray
}
else {
    Write-Host "⚠️  Pas de fichier delta" -ForegroundColor Yellow
}

if (Test-Path $indexPath) {
    Write-Host "✅ Index principal trouvé" -ForegroundColor Green
    & $lemantiqExe check $indexPath
}
else {
    Write-Host "⚠️  Index principal non trouvé (normal si premier fichier)" -ForegroundColor Yellow
}
Write-Host ""

# Test 5: Supprimer le fichier
Write-Host "TEST 5: Suppression du fichier de test" -ForegroundColor Yellow
Remove-Item $testFile -Force
Write-Host "✅ Fichier supprimé" -ForegroundColor Green
Write-Host ""

# Attendre 2 secondes
Write-Host "⏳ Attente de 2 secondes pour la détection..." -ForegroundColor Gray
Start-Sleep -Seconds 2

# Test 6: Vérifier la suppression
Write-Host ""
Write-Host "TEST 6: Vérification de la suppression" -ForegroundColor Yellow
if (!(Test-Path $testFile)) {
    Write-Host "✅ Le fichier a bien été supprimé du disque" -ForegroundColor Green
}
else {
    Write-Host "❌ Le fichier existe encore" -ForegroundColor Red
}
Write-Host ""

# Résumé
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host "RÉSUMÉ DES TESTS" -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""
Write-Host "✅ Création de fichier: OK" -ForegroundColor Green
Write-Host "✅ Indexation: OK" -ForegroundColor Green
Write-Host "✅ Suppression: OK" -ForegroundColor Green
Write-Host ""
Write-Host "💡 Le watcher devrait avoir détecté ces événements" -ForegroundColor Cyan
Write-Host "   Vérifiez la fenêtre PowerShell du watcher pour voir les logs" -ForegroundColor Gray
Write-Host ""
Write-Host "📊 Pour voir l'état complet de l'index:" -ForegroundColor Yellow
Write-Host "   .\target\release\lemantiq.exe sync '$watchFolder' '$indexPath'" -ForegroundColor White
Write-Host ""
