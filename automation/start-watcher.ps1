# ============================================================================
# Andeks Watcher - Assistant de Configuration Interactive
# ============================================================================
# Ce script vous aide à configurer et démarrer le watcher Andeks
# ============================================================================

Write-Host ""
Write-Host "╔════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║     ANDEKS WATCHER - Configuration Interactive            ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""

# Détection automatique du chemin de base
$baseDir = Split-Path -Parent $PSCommandPath
$lemantiqExe = Join-Path $baseDir "target\release\lemantiq.exe"

Write-Host "📂 Répertoire Andeks détecté : $baseDir" -ForegroundColor Gray
Write-Host ""

# Vérifier si lemantiq.exe existe en mode release
if (-not (Test-Path $lemantiqExe)) {
    Write-Host "⚠️  L'exécutable release n'existe pas encore" -ForegroundColor Yellow
    Write-Host "   Chemin attendu : $lemantiqExe" -ForegroundColor Gray
    Write-Host ""
    Write-Host "🔧 Compilation en mode release (optimisé)..." -ForegroundColor Cyan
    Write-Host "   Cela peut prendre 2-3 minutes..." -ForegroundColor Gray
    Write-Host ""
    
    $buildProcess = Start-Process -FilePath "cargo" -ArgumentList "build --release --bin lemantiq" -WorkingDirectory $baseDir -NoNewWindow -Wait -PassThru
    
    if ($buildProcess.ExitCode -eq 0) {
        Write-Host "✅ Compilation réussie !" -ForegroundColor Green
    }
    else {
        Write-Host "❌ Erreur de compilation" -ForegroundColor Red
        Read-Host "Appuyez sur Entrée pour quitter"
        exit 1
    }
    Write-Host ""
}

Write-Host "✅ Exécutable trouvé : lemantiq.exe (release)" -ForegroundColor Green
Write-Host ""

# ========== CONFIGURATION INTERACTIVE ==========
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host "CONFIGURATION DU WATCHER" -ForegroundColor Yellow
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

# Question 1 : Dossier à surveiller
Write-Host "1️⃣  Quel dossier voulez-vous surveiller ?" -ForegroundColor Cyan
Write-Host "   (Entrez le chemin complet, ex: C:\Users\xxx\Documents\MesPDFs)" -ForegroundColor Gray
Write-Host ""
$watchFolder = Read-Host "   Dossier à surveiller"

# Vérifier que le dossier existe
while (-not (Test-Path $watchFolder)) {
    Write-Host ""
    Write-Host "   ❌ Ce dossier n'existe pas : $watchFolder" -ForegroundColor Red
    Write-Host "   Voulez-vous le créer ? (O/N)" -ForegroundColor Yellow
    $create = Read-Host "   "
    
    if ($create -eq "O" -or $create -eq "o") {
        try {
            New-Item -ItemType Directory -Path $watchFolder -Force | Out-Null
            Write-Host "   ✅ Dossier créé avec succès" -ForegroundColor Green
            break
        }
        catch {
            Write-Host "   ❌ Impossible de créer le dossier : $_" -ForegroundColor Red
        }
    }
    
    Write-Host ""
    $watchFolder = Read-Host "   Dossier à surveiller"
}

Write-Host ""

# Question 2 : Emplacement de l'index
Write-Host "2️⃣  Où voulez-vous stocker l'index ?" -ForegroundColor Cyan
Write-Host "   Recommandation : Un emplacement fixe (pas dans Downloads)" -ForegroundColor Gray
Write-Host "   Proposition : C:\Andeks\index.lemantiq" -ForegroundColor Gray
Write-Host ""
$defaultIndex = "C:\Andeks\index.lemantiq"
$indexPath = Read-Host "   Chemin de l'index (Entrée = $defaultIndex)"

if ([string]::IsNullOrWhiteSpace($indexPath)) {
    $indexPath = $defaultIndex
}

# Créer le dossier parent si nécessaire
$indexDir = Split-Path -Parent $indexPath
if (-not (Test-Path $indexDir)) {
    Write-Host ""
    Write-Host "   📁 Création du dossier : $indexDir" -ForegroundColor Yellow
    New-Item -ItemType Directory -Path $indexDir -Force | Out-Null
    Write-Host "   ✅ Dossier créé" -ForegroundColor Green
}

Write-Host ""

# Question 3 : Extensions à surveiller
Write-Host "3️⃣  Quelles extensions de fichiers surveiller ?" -ForegroundColor Cyan
Write-Host "   Par défaut : PDF, DOCX, XLSX, TXT" -ForegroundColor Gray
Write-Host "   (Entrée = utiliser les valeurs par défaut)" -ForegroundColor Gray
Write-Host ""
$customExt = Read-Host "   Extensions personnalisées (ex: pdf,docx,txt) ou Entrée"

if ([string]::IsNullOrWhiteSpace($customExt)) {
    $fileFilter = "*.pdf", "*.docx", "*.xlsx", "*.txt"
}
else {
    $fileFilter = $customExt.Split(',') | ForEach-Object { "*.$($_.Trim())" }
}

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host "RÉCAPITULATIF DE LA CONFIGURATION" -ForegroundColor Yellow
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""
Write-Host "📁 Dossier surveillé : $watchFolder" -ForegroundColor White
Write-Host "📊 Index             : $indexPath" -ForegroundColor White
Write-Host "🔧 Exécutable        : $lemantiqExe" -ForegroundColor White
Write-Host "📄 Extensions        : $($fileFilter -join ', ')" -ForegroundColor White
Write-Host ""

# Demander confirmation
Write-Host "Voulez-vous démarrer le watcher avec cette configuration ? (O/N)" -ForegroundColor Cyan
$confirm = Read-Host ""

if ($confirm -ne "O" -and $confirm -ne "o") {
    Write-Host ""
    Write-Host "❌ Configuration annulée" -ForegroundColor Red
    Read-Host "Appuyez sur Entrée pour quitter"
    exit 0
}

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

# Créer un index initial si nécessaire
if (-not (Test-Path $indexPath)) {
    Write-Host "📝 Création de l'index initial..." -ForegroundColor Yellow
    Write-Host "   Indexation du dossier : $watchFolder" -ForegroundColor Gray
    Write-Host "   Cela peut prendre quelques minutes selon le nombre de fichiers..." -ForegroundColor Gray
    Write-Host ""
    
    # Utiliser la commande sync de lemantiq (qui utilise notre code parallèle optimisé)
    $syncOutput = & $lemantiqExe sync $watchFolder $indexPath 2>&1
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Index initial créé avec succès" -ForegroundColor Green
        Write-Host "$syncOutput" -ForegroundColor Gray
    }
    else {
        Write-Host "⚠️  Avertissement lors de la création de l'index" -ForegroundColor Yellow
        Write-Host "$syncOutput" -ForegroundColor Gray
    }
    Write-Host ""
}

# ========== DÉMARRAGE DU WATCHER ==========
Write-Host "🚀 Démarrage du watcher..." -ForegroundColor Cyan
Write-Host ""

# Fonction de test de correspondance
function Test-FileMatch {
    param([string]$path)
    foreach ($filter in $script:fileFilter) {
        if ($path -like $filter) { return $true }
    }
    return $false
}

# Création du FileSystemWatcher
$watcher = New-Object System.IO.FileSystemWatcher
$watcher.Path = $watchFolder
$watcher.IncludeSubdirectories = $true
$watcher.NotifyFilter = [System.IO.NotifyFilters]::FileName -bor [System.IO.NotifyFilters]::LastWrite -bor [System.IO.NotifyFilters]::Size

# Événement : Création
$onCreated = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[+] AJOUT    " -NoNewline -ForegroundColor Green
    Write-Host "$path" -ForegroundColor White
    
    Start-Sleep -Milliseconds 500
    
    try {
        & $using:lemantiqExe insert $path $using:indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Indexé" -ForegroundColor Green
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# Événement : Modification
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

# Événement : Suppression
$onDeleted = {
    $path = $Event.SourceEventArgs.FullPath
    if (-not (Test-FileMatch $path)) { return }
    
    Write-Host "[$(Get-Date -Format 'HH:mm:ss')] " -NoNewline -ForegroundColor Gray
    Write-Host "[-] SUPPR    " -NoNewline -ForegroundColor Red
    Write-Host "$path" -ForegroundColor White
    
    try {
        & $using:lemantiqExe delete $path $using:indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Retiré" -ForegroundColor Red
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
        & $using:lemantiqExe insert $newPath $using:indexPath 2>&1 | Out-Null
        Write-Host "    ✅ Mis à jour" -ForegroundColor Magenta
    }
    catch {
        Write-Host "    ❌ Erreur : $_" -ForegroundColor Red
    }
}

# Enregistrement des événements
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
Write-Host "  • Les fichiers ajoutés/modifiés/supprimés seront détectés automatiquement" -ForegroundColor White
Write-Host "  • Appuyez sur Ctrl+C pour arrêter le watcher" -ForegroundColor White
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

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
    
    Write-Host "✅ Watcher arrêté proprement" -ForegroundColor Green
    Write-Host ""
    Write-Host "💡 Pour redémarrer, relancez ce script" -ForegroundColor Cyan
    Write-Host ""
}
