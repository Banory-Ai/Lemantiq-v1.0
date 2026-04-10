# Script simplifie pour telecharger Pdfium
$ErrorActionPreference = "Stop"

Write-Host "Telechargement de la bibliotheque Pdfium..." -ForegroundColor Cyan

# URL directe vers la DLL Windows x64
$url = "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F6721/pdfium-win-x64.tgz"
$tempFile = "pdfium-temp.tgz"

# Creer le dossier target/release si necessaire
$releaseDir = ".\target\release"
if (-not (Test-Path $releaseDir)) {
    New-Item -ItemType Directory -Path $releaseDir -Force | Out-Null
}

Write-Host "Telechargement en cours..." -ForegroundColor Yellow
Invoke-WebRequest -Uri $url -OutFile $tempFile -UseBasicParsing

Write-Host "Extraction..." -ForegroundColor Yellow
tar -xzf $tempFile

# Copier la DLL
if (Test-Path ".\bin\pdfium.dll") {
    Copy-Item ".\bin\pdfium.dll" "$releaseDir\pdfium.dll" -Force
    Write-Host "DLL installee dans: $releaseDir\pdfium.dll" -ForegroundColor Green
    
    # Nettoyer
    Remove-Item $tempFile -Force
    Remove-Item ".\bin" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item ".\lib" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item ".\include" -Recurse -Force -ErrorAction SilentlyContinue
    
    Write-Host "Installation terminee!" -ForegroundColor Green
}
else {
    Write-Host "Erreur: DLL non trouvee" -ForegroundColor Red
    exit 1
}
