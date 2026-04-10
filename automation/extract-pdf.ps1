# Script d'extraction PDF avec gestion automatique de la DLL
param(
    [Parameter(Mandatory = $true)]
    [string]$InputDir,
    
    [Parameter(Mandatory = $false)]
    [string]$OutputFile = "pdf-segments.jsonl"
)

$ErrorActionPreference = "Stop"

Write-Host "🚀 Extraction PDF avec Pdfium (moteur Chrome)" -ForegroundColor Cyan

# 1. Vérifier/Installer la DLL
$dllName = "pdfium.dll"
$dllSource = ".\target\release\$dllName"
$dllTarget = ".\$dllName"

if (-not (Test-Path $dllTarget)) {
    if (Test-Path $dllSource) {
        Write-Host "📦 Copie de la DLL depuis target/release..." -ForegroundColor Cyan
        Copy-Item $dllSource $dllTarget -Force
    }
    else {
        Write-Host "⬇️  DLL non trouvée. Téléchargement..." -ForegroundColor Yellow
        .\update-pdfium.ps1
        if (Test-Path $dllSource) {
            Copy-Item $dllSource $dllTarget -Force
        }
        else {
            Write-Host "❌ Impossible de trouver la DLL même après téléchargement." -ForegroundColor Red
            exit 1
        }
    }
}

# 2. Compiler si nécessaire
$exePath = ".\target\release\extract_rust.exe"
if (-not (Test-Path $exePath)) {
    Write-Host "⚙️  Compilation..." -ForegroundColor Magenta
    cargo build --release --bin extract_rust
    if ($LASTEXITCODE -ne 0) { exit 1 }
}

# 3. Exécuter l'extraction
Write-Host "📄 Extraction en cours de: $InputDir" -ForegroundColor Yellow
Write-Host "💾 Sortie vers: $OutputFile" -ForegroundColor Yellow
Write-Host ""

& $exePath $InputDir $OutputFile

if ($LASTEXITCODE -eq 0) {
    Write-Host ""
    Write-Host "✅ Extraction terminée!" -ForegroundColor Green
    
    if (Test-Path $OutputFile) {
        $lineCount = (Get-Content $OutputFile | Measure-Object -Line).Lines
        $sizeKB = [math]::Round((Get-Item $OutputFile).Length / 1KB, 2)
        Write-Host "📊 Résultats:" -ForegroundColor Cyan
        Write-Host "   - Segments extraits: $lineCount" -ForegroundColor White
        Write-Host "   - Taille: $sizeKB KB" -ForegroundColor White
    }
}
else {
    Write-Host ""
    Write-Host "❌ Erreur lors de l'extraction (code: $LASTEXITCODE)" -ForegroundColor Red
    exit 1
}
