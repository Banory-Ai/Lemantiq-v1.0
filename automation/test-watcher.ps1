# ============================================================================
# Test du Watcher Andeks - Version de démonstration
# ============================================================================

# Configuration pour le test
$watchFolder = "C:\Users\xxx\Downloads\Andeks-v1\test-watcher"
$indexPath = "C:\Users\xxx\Downloads\Andeks-v1\test-index.lemantiq"
$lemantiqExe = "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe"

# Extensions surveillées
$fileFilter = "*.txt", "*.pdf"

Write-Host "╔════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║          ANDEKS WATCHER - MODE TEST                        ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""
Write-Host "📁 Dossier test : $watchFolder" -ForegroundColor White
Write-Host "📊 Index test   : $indexPath" -ForegroundColor White
Write-Host ""

# Créer le dossier de test s'il n'existe pas
if (-not (Test-Path $watchFolder)) {
    New-Item -ItemType Directory -Path $watchFolder -Force | Out-Null
    Write-Host "✅ Dossier de test créé" -ForegroundColor Green
}

# Vérifier l'exécutable
if (-not (Test-Path $lemantiqExe)) {
    Write-Host "❌ ERREUR : lemantiq.exe non trouvé !" -ForegroundColor Red
    exit 1
}

# Créer un index vide si nécessaire
if (-not (Test-Path $indexPath)) {
    Write-Host "📝 Création d'un index de test vide..." -ForegroundColor Yellow
    # On va créer un fichier texte temporaire pour initialiser l'index
    $tempFile = Join-Path $watchFolder "init.txt"
    "Fichier d'initialisation" | Out-File -FilePath $tempFile -Encoding UTF8
    
    Write-Host "   Initialisation de l'index..." -ForegroundColor Gray
    & $lemantiqExe insert $tempFile $indexPath 2>&1 | Out-Null
    Remove-Item $tempFile -Force
    Write-Host "✅ Index de test créé" -ForegroundColor Green
}

Write-Host ""
Write-Host "🚀 Démarrage du watcher..." -ForegroundColor Cyan
Write-Host ""

# Fonction de test de correspondance
function Test-FileMatch {
    param([string]$path)
    foreach ($filter in $fileFilter) {
        if ($path -like $filter) { return $true }
    }
    return $false
}

# Création du FileSystemWatcher
$watcher = New-Object System.IO.FileSystemWatcher
$watcher.Path = $watchFolder
$watcher.IncludeSubdirectories = $true
$watcher.NotifyFilter = [System.IO.NotifyFilters]::FileName -bor [System.IO.NotifyFilters]::LastWrite

# Événement : Création
$onCreated = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[+] AJOUT    " -NoNewline -ForegroundColor Green
    Write-Host "$path" -ForegroundColor White
    
    Start-Sleep -Milliseconds 500
    
    try {
        $output = & $using:lemantiqExe insert $path $using:indexPath 2>&1
        Write-Host "    ✅ $output" -ForegroundColor Green
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# Événement : Suppression
$onDeleted = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[-] SUPPR    " -NoNewline -ForegroundColor Red
    Write-Host "$path" -ForegroundColor White
    
    try {
        $output = & $using:lemantiqExe delete $path $using:indexPath 2>&1
        Write-Host "    ✅ $output" -ForegroundColor Red
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# Événement : Renommage
$onRenamed = {
    $oldPath = $Event.SourceEventArgs.OldFullPath
    $newPath = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $newPath)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[→] RENOMMÉ  " -NoNewline -ForegroundColor Magenta
    Write-Host "$oldPath → $newPath" -ForegroundColor White
    
    try {
        & $using:lemantiqExe delete $oldPath $using:indexPath 2>&1 | Out-Null
        $output = & $using:lemantiqExe insert $newPath $using:indexPath 2>&1
        Write-Host "    ✅ $output" -ForegroundColor Magenta
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# Enregistrement des événements
$handlers = @()
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Created -Action $onCreated
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Deleted -Action $onDeleted
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Renamed -Action $onRenamed

# Démarrage
$watcher.EnableRaisingEvents = $true

Write-Host "✅ Watcher actif !" -ForegroundColor Green
Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host "INSTRUCTIONS DE TEST :" -ForegroundColor Yellow
Write-Host "1. Ouvrez l'Explorateur : $watchFolder" -ForegroundColor White
Write-Host "2. Créez un fichier .txt (ex: test.txt)" -ForegroundColor White
Write-Host "3. Modifiez-le, renommez-le, supprimez-le" -ForegroundColor White
Write-Host "4. Observez les événements ci-dessous" -ForegroundColor White
Write-Host "5. Appuyez sur Ctrl+C pour arrêter" -ForegroundColor White
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

# Ouvrir automatiquement l'explorateur
Start-Process explorer.exe $watchFolder

# Boucle d'attente
try {
    while ($true) {
        Start-Sleep -Seconds 1
    }
}
finally {
    Write-Host ""
    Write-Host "🛑 Arrêt du watcher..." -ForegroundColor Yellow
    
    $watcher.EnableRaisingEvents = $false
    $handlers | ForEach-Object { Unregister-Event -SourceIdentifier $_.Name }
    $watcher.Dispose()
    
    Write-Host "✅ Test terminé" -ForegroundColor Green
    Write-Host ""
    Write-Host "📊 Pour vérifier l'index :" -ForegroundColor Cyan
    Write-Host "   .\target\release\lemantiq.exe check $indexPath" -ForegroundColor White
}
