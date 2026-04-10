# ============================================================================
# Installation du Watcher Andeks comme Tâche Planifiée Windows
# ============================================================================
# Ce script configure le watcher pour démarrer automatiquement avec Windows
# et s'exécuter en arrière-plan (sans fenêtre visible).
#
# PRÉREQUIS : Exécuter ce script en tant qu'Administrateur
# ============================================================================

# Vérification des droits administrateur
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    Write-Host "❌ ERREUR : Ce script doit être exécuté en tant qu'Administrateur" -ForegroundColor Red
    Write-Host "   Clic droit → Exécuter en tant qu'administrateur" -ForegroundColor Yellow
    Read-Host "Appuyez sur Entrée pour quitter"
    exit 1
}

Write-Host "╔════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║     INSTALLATION ANDEKS WATCHER - Tâche Planifiée         ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""

# Chemins (à adapter si nécessaire)
$scriptPath = "C:\Users\xxx\Downloads\Andeks-v1\andeks-watcher.ps1"
$taskName = "Andeks Watcher"

# Vérification de l'existence du script
if (-not (Test-Path $scriptPath)) {
    Write-Host "❌ ERREUR : Le script watcher n'existe pas !" -ForegroundColor Red
    Write-Host "   Chemin attendu : $scriptPath" -ForegroundColor Yellow
    Read-Host "Appuyez sur Entrée pour quitter"
    exit 1
}

# Suppression de l'ancienne tâche si elle existe
$existingTask = Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue
if ($existingTask) {
    Write-Host "⚠️  Une tâche '$taskName' existe déjà. Suppression..." -ForegroundColor Yellow
    Unregister-ScheduledTask -TaskName $taskName -Confirm:$false
}

# Création de l'action (exécution du script PowerShell en mode caché)
$action = New-ScheduledTaskAction `
    -Execute "powershell.exe" `
    -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$scriptPath`""

# Déclencheur : au démarrage de la session utilisateur
$trigger = New-ScheduledTaskTrigger -AtLogOn

# Paramètres : exécution en arrière-plan, redémarrage automatique si échec
$settings = New-ScheduledTaskSettingsSet `
    -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries `
    -StartWhenAvailable `
    -RestartCount 3 `
    -RestartInterval (New-TimeSpan -Minutes 1)

# Principal : exécution avec les droits de l'utilisateur actuel
$principal = New-ScheduledTaskPrincipal `
    -UserId $env:USERNAME `
    -LogonType Interactive `
    -RunLevel Limited

# Enregistrement de la tâche
try {
    Register-ScheduledTask `
        -TaskName $taskName `
        -Action $action `
        -Trigger $trigger `
        -Settings $settings `
        -Principal $principal `
        -Description "Surveillance automatique des fichiers pour l'indexation Andeks" | Out-Null
    
    Write-Host "✅ Tâche planifiée créée avec succès !" -ForegroundColor Green
    Write-Host ""
    Write-Host "📋 Détails de la tâche :" -ForegroundColor Cyan
    Write-Host "   Nom         : $taskName" -ForegroundColor White
    Write-Host "   Script      : $scriptPath" -ForegroundColor White
    Write-Host "   Déclencheur : Au démarrage de session" -ForegroundColor White
    Write-Host "   Mode        : Arrière-plan (caché)" -ForegroundColor White
    Write-Host ""
    Write-Host "💡 Le watcher démarrera automatiquement à la prochaine connexion" -ForegroundColor Cyan
    Write-Host ""
    
    # Proposition de démarrage immédiat
    $start = Read-Host "Voulez-vous démarrer le watcher maintenant ? (O/N)"
    if ($start -eq "O" -or $start -eq "o") {
        Start-ScheduledTask -TaskName $taskName
        Write-Host "✅ Watcher démarré en arrière-plan" -ForegroundColor Green
        Write-Host "   Vérifiez dans le Gestionnaire des tâches → Détails → powershell.exe" -ForegroundColor Gray
    }
    
} catch {
    Write-Host "❌ ERREUR lors de la création de la tâche : $_" -ForegroundColor Red
}

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host "Pour gérer la tâche :" -ForegroundColor Cyan
Write-Host "  • Ouvrir : Planificateur de tâches → Bibliothèque" -ForegroundColor White
Write-Host "  • Arrêter : Stop-ScheduledTask -TaskName '$taskName'" -ForegroundColor White
Write-Host "  • Supprimer : Unregister-ScheduledTask -TaskName '$taskName'" -ForegroundColor White
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor DarkGray
Write-Host ""

Read-Host "Appuyez sur Entrée pour quitter"
