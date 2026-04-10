# Test simple du watcher Andeks
$ErrorActionPreference = "Stop"

$watchFolder = "C:\Users\xxx\Downloads\Andeks-v1\test-watcher"
$indexPath = "C:\Users\xxx\Downloads\Andeks-v1\test-index.lemantiq"
$lemantiqExe = "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe"

Write-Host "=== ANDEKS WATCHER TEST ===" -ForegroundColor Cyan
Write-Host "Dossier: $watchFolder"
Write-Host "Index: $indexPath"
Write-Host ""

# Créer le dossier
if (!(Test-Path $watchFolder)) {
    New-Item -ItemType Directory -Path $watchFolder | Out-Null
    Write-Host "[OK] Dossier créé" -ForegroundColor Green
}

# Vérifier lemantiq.exe
if (!(Test-Path $lemantiqExe)) {
    Write-Host "[ERREUR] lemantiq.exe introuvable" -ForegroundColor Red
    exit 1
}

Write-Host "[OK] Exécutable trouvé" -ForegroundColor Green
Write-Host ""
Write-Host "Watcher démarré - Surveillez le dossier test-watcher" -ForegroundColor Yellow
Write-Host "Appuyez sur Ctrl+C pour arrêter" -ForegroundColor Yellow
Write-Host ""

# Créer le watcher
$watcher = New-Object System.IO.FileSystemWatcher
$watcher.Path = $watchFolder
$watcher.IncludeSubdirectories = $true
$watcher.EnableRaisingEvents = $true

# Script pour création
$actionCreated = {
    $path = $Event.SourceEventArgs.FullPath
    $name = $Event.SourceEventArgs.Name
    Write-Host "[+] Fichier créé: $name" -ForegroundColor Green
}

# Script pour suppression
$actionDeleted = {
    $path = $Event.SourceEventArgs.FullPath
    $name = $Event.SourceEventArgs.Name
    Write-Host "[-] Fichier supprimé: $name" -ForegroundColor Red
}

# Enregistrer les événements
$created = Register-ObjectEvent -InputObject $watcher -EventName Created -Action $actionCreated
$deleted = Register-ObjectEvent -InputObject $watcher -EventName Deleted -Action $actionDeleted

# Ouvrir l'explorateur
Start-Process explorer.exe $watchFolder

# Attendre
try {
    while ($true) { Start-Sleep -Seconds 1 }
}
finally {
    Write-Host ""
    Write-Host "Arrêt du watcher..." -ForegroundColor Yellow
    Unregister-Event -SourceIdentifier $created.Name
    Unregister-Event -SourceIdentifier $deleted.Name
    $watcher.Dispose()
    Write-Host "Terminé" -ForegroundColor Green
}
