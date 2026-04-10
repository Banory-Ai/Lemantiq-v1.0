# ============================================================================
# Andeks Watcher - Démarrage Rapide (Pré-configuré)
# ============================================================================
# Configuration pour : C:\Users\xxx\Downloads\biome-v1\test_corpus
# ============================================================================

$ErrorActionPreference = "Stop"

# Configuration pré-définie
$watchFolder = "C:\Users\xxx\Downloads\biome-v1\test_corpus"
$indexPath = "C:\Users\xxx\Downloads\Andeks-v1\corpus-index.lemantiq"
$lemantiqExe = "C:\Users\xxx\Downloads\Andeks-v1\target\release\lemantiq.exe"
$fileFilter = "*.pdf", "*.docx", "*.xlsx", "*.txt"

Write-Host ""
Write-Host "╔════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║          ANDEKS WATCHER - Démarrage Rapide                 ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""
Write-Host "📁 Dossier surveillé : $watchFolder" -ForegroundColor White
Write-Host "📊 Index             : $indexPath" -ForegroundColor White
Write-Host "🔧 Exécutable        : lemantiq.exe (release)" -ForegroundColor White
Write-Host "📄 Extensions        : $($fileFilter -join ', ')" -ForegroundColor White
Write-Host ""

# Vérifications
if (-not (Test-Path $watchFolder)) {
    Write-Host "❌ ERREUR : Le dossier surveillé n'existe pas !" -ForegroundColor Red
    Write-Host "   $watchFolder" -ForegroundColor Yellow
    Read-Host "Appuyez sur Entrée pour quitter"
    exit 1
}

if (-not (Test-Path $lemantiqExe)) {
    Write-Host "❌ ERREUR : lemantiq.exe introuvable !" -ForegroundColor Red
    Write-Host "   $lemantiqExe" -ForegroundColor Yellow
    Read-Host "Appuyez sur Entrée pour quitter"
    exit 1
}

Write-Host "✅ Vérifications OK" -ForegroundColor Green
Write-Host ""

# Créer/synchroniser l'index
if (-not (Test-Path $indexPath)) {
    Write-Host "📝 Création de l'index initial..." -ForegroundColor Yellow
    Write-Host "   Indexation en cours (extraction parallèle activée)..." -ForegroundColor Gray
    Write-Host ""
    
    $syncStart = Get-Date
    & $lemantiqExe sync $watchFolder $indexPath
    $syncDuration = (Get-Date) - $syncStart
    
    Write-Host ""
    Write-Host "✅ Index créé en $($syncDuration.TotalSeconds.ToString('0.0'))s" -ForegroundColor Green
    Write-Host ""
}
else {
    Write-Host "📊 Index existant trouvé" -ForegroundColor Green
    Write-Host "   Synchronisation rapide..." -ForegroundColor Gray
    Write-Host ""
    
    & $lemantiqExe sync $watchFolder $indexPath
    
    Write-Host ""
}

# Afficher les stats de l'index
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
$checkOutput = & $lemantiqExe check $indexPath 2>&1
Write-Host "📊 État de l'index : $checkOutput" -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

# Démarrer le watcher
Write-Host "🚀 Démarrage du watcher..." -ForegroundColor Cyan
Write-Host ""

# Fonction de test
function Test-FileMatch {
    param([string]$path)
    foreach ($filter in $script:fileFilter) {
        if ($path -like $filter) { return $true }
    }
    return $false
}

# FileSystemWatcher
$watcher = New-Object System.IO.FileSystemWatcher
$watcher.Path = $watchFolder
$watcher.IncludeSubdirectories = $true
$watcher.NotifyFilter = [System.IO.NotifyFilters]::FileName -bor [System.IO.NotifyFilters]::LastWrite -bor [System.IO.NotifyFilters]::Size

# Événements
$onCreated = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[+] AJOUT    " -NoNewline -ForegroundColor Green
    Write-Host "$path" -ForegroundColor White
    
    Start-Sleep -Milliseconds 500
    
    try {
        $output = & $using:lemantiqExe insert $path $using:indexPath 2>&1
        if ($output -match "(\d+) chunks") {
            $chunkCount = $matches[1]
            Write-Host "    ✅ $chunkCount chunks indexés" -ForegroundColor Green
        }
        else {
            Write-Host "    ✅ Indexé" -ForegroundColor Green
        }
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

$onChanged = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[~] MODIF    " -NoNewline -ForegroundColor Yellow
    Write-Host "$path" -ForegroundColor White
    
    Start-Sleep -Milliseconds 2000
    
    if (Test-Path $path) {
        try {
            & $using:lemantiqExe delete $path $using:indexPath 2>&1 | Out-Null
            & $using:lemantiqExe insert $path $using:indexPath 2>&1 | Out-Null
            Write-Host "    ✅ Réindexé" -ForegroundColor Yellow
        }
        catch {
            Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
        }
    }
}

$onDeleted = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[-] SUPPR    " -NoNewline -ForegroundColor Red
    Write-Host "$path" -ForegroundColor White
    
    try {
        & $using:lemantiqExe delete $path $using:indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Retiré de l'index" -ForegroundColor Red
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

$onRenamed = {
    $oldPath = $Event.SourceEventArgs.OldFullPath
    $newPath = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $newPath)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[→] RENOMMÉ  " -NoNewline -ForegroundColor Magenta
    $oldName = Split-Path -Leaf $oldPath
    $newName = Split-Path -Leaf $newPath
    Write-Host "$oldName → $newName" -ForegroundColor White
    
    try {
        & $using:lemantiqExe delete $oldPath $using:indexPath 2>&1 | Out-Null
        & $using:lemantiqExe insert $newPath $using:indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Mis à jour" -ForegroundColor Magenta
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# Enregistrement
$handlers = @()
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Created -Action $onCreated
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Changed -Action $onChanged
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Deleted -Action $onDeleted
$handlers += Register-ObjectEvent -InputObject $watcher -EventName Renamed -Action $onRenamed

# Démarrage
$watcher.EnableRaisingEvents = $true

Write-Host "✅ Watcher actif - Surveillance en temps réel" -ForegroundColor Green
Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host "💡 CONSEILS :" -ForegroundColor Yellow
Write-Host "  • Minimisez cette fenêtre (ne la fermez pas)" -ForegroundColor White
Write-Host "  • Tous les changements sont détectés automatiquement" -ForegroundColor White
Write-Host "  • Appuyez sur Ctrl+C pour arrêter" -ForegroundColor White
Write-Host ""
Write-Host "📌 COMMANDES UTILES :" -ForegroundColor Yellow
Write-Host "  • Recherche : .\target\release\lemantiq.exe search 'votre requête' $indexPath" -ForegroundColor White
Write-Host "  • Stats : .\target\release\lemantiq.exe check $indexPath" -ForegroundColor White
Write-Host "  • Consolidation : .\target\release\lemantiq.exe consolidate $indexPath" -ForegroundColor White
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

# Boucle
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
    
    Write-Host "✅ Watcher arrêté proprement" -ForegroundColor Green
    Write-Host ""
}
