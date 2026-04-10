# Script simplifie pour telecharger la derniere version de Pdfium
$ErrorActionPreference = "Stop"

Write-Host "Telechargement de la DERNIERE version de Pdfium..." -ForegroundColor Cyan

# URL vers la derniere release
$url = "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz"
$tempFile = "pdfium-temp.tgz"
$releaseDir = ".\target\release"

Write-Host "Telechargement..." -ForegroundColor Yellow
Invoke-WebRequest -Uri $url -OutFile $tempFile -UseBasicParsing

Write-Host "Extraction..." -ForegroundColor Yellow
tar -xzf $tempFile

if (Test-Path ".\bin\pdfium.dll") {
    Copy-Item ".\bin\pdfium.dll" "$releaseDir\pdfium.dll" -Force
    Copy-Item ".\bin\pdfium.dll" ".\pdfium.dll" -Force
    Write-Host "DLL mise a jour dans: $releaseDir\pdfium.dll" -ForegroundColor Green
    
    # Nettoyer
    Remove-Item $tempFile -Force
    Remove-Item ".\bin" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item ".\lib" -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item ".\include" -Recurse -Force -ErrorAction SilentlyContinue
    
    Write-Host "Mise a jour terminee!" -ForegroundColor Green
}
else {
    Write-Host "Erreur: DLL non trouvee" -ForegroundColor Red
    exit 1
}
