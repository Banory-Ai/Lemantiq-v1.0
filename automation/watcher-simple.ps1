# Andeks Watcher - Version Simplifiée
# Configuration pour: C:\Users\xxx\Downloads\biome-v1\test_corpus

$watchFolder = "C:\Users\xxx\Downloads\biome-v1\test_corpus"
$indexPath = "C:\Users\xxx\Downloads\Andeks-v1\corpus-index.lemantiq"
$lemantiqExe = "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe"

Write-Host "=== ANDEKS WATCHER ===" -ForegroundColor Cyan
Write-Host "Dossier: $watchFolder"
Write-Host "Index: $indexPath"
Write-Host ""

# Vérifications
if (!(Test-Path $watchFolder)) {
    Write-Host "[ERREUR] Dossier introuvable" -ForegroundColor Red
    exit 1
}

if (!(Test-Path $lemantiqExe)) {
    Write-Host "[ERREUR] lemantiq.exe introuvable" -ForegroundColor Red
    exit 1
}

Write-Host "[OK] Vérifications passées" -ForegroundColor Green
Write-Host ""

# Créer l'index si nécessaire
if (!(Test-Path $indexPath)) {
    Write-Host "Création de l'index initial..." -ForegroundColor Yellow
    & $lemantiqExe sync $watchFolder $indexPath
    Write-Host ""
}

# Stats
Write-Host "Stats de l'index:" -ForegroundColor Cyan
& $lemantiqExe check $indexPath
Write-Host ""

# Watcher
Write-Host "Démarrage du watcher..." -ForegroundColor Cyan
Write-Host ""

$watcher = New-Object System.IO.FileSystemWatcher
$watcher.Path = $watchFolder
$watcher.IncludeSubdirectories = $true
$watcher.EnableRaisingEvents = $true

$actionCreated = {
    $path = $Event.SourceEventArgs.FullPath
    $name = $Event.SourceEventArgs.Name
    Write-Host "[+] Créé: $name" -ForegroundColor Green
    & "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe" insert $path "C:\Users\xxx\Downloads\Andeks-v1\corpus-index.lemantiq" 2>&1 | Out-Null
}

$actionDeleted = {
    $path = $Event.SourceEventArgs.FullPath
    $name = $Event.SourceEventArgs.Name
    Write-Host "[-] Supprimé: $name" -ForegroundColor Red
    & "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe" delete $path "C:\Users\xxx\Downloads\Andeks-v1\corpus-index.lemantiq" 2>&1 | Out-Null
}

$created = Register-ObjectEvent -InputObject $watcher -EventName Created -Action $actionCreated
$deleted = Register-ObjectEvent -InputObject $watcher -EventName Deleted -Action $actionDeleted

Write-Host "[OK] Watcher actif" -ForegroundColor Green
Write-Host "Appuyez sur Ctrl+C pour arrêter" -ForegroundColor Yellow
Write-Host ""

try {
    while ($true) { Start-Sleep -Seconds 1 }
}
finally {
    Write-Host ""
    Write-Host "Arrêt..." -ForegroundColor Yellow
    Unregister-Event -SourceIdentifier $created.Name
    Unregister-Event -SourceIdentifier $deleted.Name
    $watcher.Dispose()
    Write-Host "Terminé" -ForegroundColor Green
}
