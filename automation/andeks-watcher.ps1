# ============================================================================
# Andeks Watcher - Surveillance automatique des fichiers pour indexation
# ============================================================================
# Ce script surveille un dossier et met à jour automatiquement l'index Andeks
# lorsque des fichiers sont ajoutés, modifiés, supprimés ou renommés.
#
# CONFIGURATION :
# 1. Modifiez les chemins ci-dessous selon votre configuration
# 2. Exécutez : Right-click → "Exécuter avec PowerShell"
# 3. Minimisez la fenêtre - le watcher continue de fonctionner
# 4. Ctrl+C pour arrêter
# ============================================================================

# ========== CONFIGURATION - À ADAPTER ==========
$watchFolder = "C:\Users\xxx\Documents\Corpus"           # Dossier à surveiller
$indexPath   = "C:\Users\xxx\Downloads\Andeks-v1\index.lemantiq"  # Chemin de l'index
$lemantiqExe = "C:\Users\xxx\Downloads\Andeks-v1\target\debug\lemantiq.exe"  # Exécutable lemantiq

# Extensions de fichiers à surveiller (séparées par |)
$fileFilter = "*.pdf", "*.docx", "*.xlsx", "*.txt"
# ================================================

Write-Host "╔════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║          ANDEKS WATCHER - Surveillance Active              ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""
Write-Host "📁 Dossier surveillé : $watchFolder" -ForegroundColor White
Write-Host "📊 Index             : $indexPath" -ForegroundColor White
Write-Host "🔧 Lemantiq          : $lemantiqExe" -ForegroundColor White
Write-Host ""

# Vérification de l'existence des chemins
if (-not (Test-Path $watchFolder)) {
    Write-Host "❌ ERREUR : Le dossier surveillé n'existe pas !" -ForegroundColor Red
    Write-Host "   Chemin : $watchFolder" -ForegroundColor Yellow
    Read-Host "Appuyez sur Entrée pour quitter"
    exit 1
}

if (-not (Test-Path $lemantiqExe)) {
    Write-Host "❌ ERREUR : L'exécutable lemantiq n'existe pas !" -ForegroundColor Red
    Write-Host "   Chemin : $lemantiqExe" -ForegroundColor Yellow
    Write-Host "   💡 Compilez d'abord avec : cargo build" -ForegroundColor Cyan
    Read-Host "Appuyez sur Entrée pour quitter"
    exit 1
}

# Création du FileSystemWatcher
$watcher = New-Object System.IO.FileSystemWatcher
$watcher.Path = $watchFolder
$watcher.IncludeSubdirectories = $true
$watcher.NotifyFilter = [System.IO.NotifyFilters]::FileName -bor 
                        [System.IO.NotifyFilters]::LastWrite -bor 
                        [System.IO.NotifyFilters]::Size

# Fonction pour vérifier si le fichier correspond aux filtres
function Test-FileMatch {
    param([string]$path)
    foreach ($filter in $fileFilter) {
        if ($path -like $filter) { return $true }
    }
    return $false
}

# ========== ÉVÉNEMENT : CRÉATION ==========
$onCreated = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[+] AJOUT    " -NoNewline -ForegroundColor Green
    Write-Host "$path" -ForegroundColor White
    
    # Attendre que le fichier soit complètement écrit (évite les erreurs de verrouillage)
    Start-Sleep -Milliseconds 500
    
    try {
        & $lemantiqExe insert $path $indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Indexé avec succès" -ForegroundColor Green
    } catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# ========== ÉVÉNEMENT : MODIFICATION ==========
$onChanged = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[~] MODIF    " -NoNewline -ForegroundColor Yellow
    Write-Host "$path" -ForegroundColor White
    
    # Debounce : attendre 2 secondes pour éviter les doublons pendant la copie
    Start-Sleep -Milliseconds 2000
    
    if (Test-Path $path) {
        try {
            # Supprimer l'ancienne version puis réinsérer
            & $lemantiqExe delete $path $indexPath 2>&1 | Out-Null
            & $lemantiqExe insert $path $indexPath 2>&1 | Out-Null
            Write-Host "    ✅ Réindexé avec succès" -ForegroundColor Yellow
        } catch {
            Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
        }
    }
}

# ========== ÉVÉNEMENT : SUPPRESSION ==========
$onDeleted = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[-] SUPPR    " -NoNewline -ForegroundColor Red
    Write-Host "$path" -ForegroundColor White
    
    try {
        & $lemantiqExe delete $path $indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Retiré de l'index" -ForegroundColor Red
    } catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# ========== ÉVÉNEMENT : RENOMMAGE ==========
$onRenamed = {
    $oldPath = $Event.SourceEventArgs.OldFullPath
    $newPath = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $newPath)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[→] RENOMMÉ  " -NoNewline -ForegroundColor Magenta
    Write-Host "$oldPath" -ForegroundColor Gray -NoNewline
    Write-Host " → " -ForegroundColor White -NoNewline
    Write-Host "$newPath" -ForegroundColor White
    
    try {
        & $lemantiqExe delete $oldPath $indexPath 2>&1 | Out-Null
        & $lemantiqExe insert $newPath $indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Index mis à jour" -ForegroundColor Magenta
    } catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# Enregistrement des événements
$handlers = @()
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Created -Action $onCreated
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Changed -Action $onChanged
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Deleted -Action $onDeleted
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Renamed -Action $onRenamed

# Démarrage de la surveillance
$watcher.EnableRaisingEvents = $true

Write-Host ""
Write-Host "✅ Surveillance active - Les fichiers sont surveillés en temps réel" -ForegroundColor Green
Write-Host "💡 Appuyez sur Ctrl+C pour arrêter le watcher" -ForegroundColor Cyan
Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

# Boucle infinie (le script reste actif)
try {
    while ($true) {
        Start-Sleep -Seconds 1
    }
} finally {
    # Nettoyage lors de l'arrêt (Ctrl+C)
    Write-Host ""
    Write-Host "🛑 Arrêt du watcher..." -ForegroundColor Yellow
    
    $watcher.EnableRaisingEvents = $false
    $handlers | ForEach-Object { Unregister-Event -SourceIdentifier $_.Name }
    $watcher.Dispose()
    
    Write-Host "✅ Watcher arrêté proprement" -ForegroundColor Green
}
