#!/usr/bin/env pwsh
# ============================================================================
# Linguae Magister — Script de Packaging Windows (x86_64)
# ============================================================================
# Usage :
#   pwsh ./installer/windows/build-installer.ps1
#
# Produit dans ./dist/ :
#   - LinguaeMagister-Setup-v<version>-x86_64.exe (via Inno Setup 6 si ISCC.exe est installé)
#   - LinguaeMagister-v<version>-windows-x86_64.zip (archive autonome sans installateur)
#   - SHA256SUMS.txt (empreintes SHA-256 utilisées par le système de mise à jour)
# ============================================================================

$ErrorActionPreference = "Stop"

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $RepoRoot

# Extraire la version depuis Cargo.toml
$CargoToml = Get-Content (Join-Path $RepoRoot "Cargo.toml") -Raw
if ($CargoToml -match 'version\s*=\s*"([^"]+)"') {
    $Version = $Matches[1]
} else {
    throw "Impossible de lire la version depuis Cargo.toml"
}

Write-Host "==> Compilation de Linguae Magister v$Version (release)..." -ForegroundColor Cyan
cargo build -p magister-app --release

$ExePath = Join-Path $RepoRoot "target\release\linguae-magister.exe"
if (-not (Test-Path $ExePath)) {
    throw "Binaire introuvable : $ExePath"
}

$DistDir = Join-Path $RepoRoot "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

# 1. Créer l'archive ZIP Windows autonome
$ZipName = "LinguaeMagister-v$Version-windows-x86_64.zip"
$ZipPath = Join-Path $DistDir $ZipName
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
Compress-Archive -Path $ExePath, (Join-Path $RepoRoot "README.md") -DestinationPath $ZipPath
Write-Host "==> Archive autonome créée : dist\$ZipName" -ForegroundColor Green

# 2. Rechercher Inno Setup 6 (ISCC.exe) pour générer l'installateur .exe
$CandidateIscc = @(
    (Get-Command iscc -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles}\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1

if ($CandidateIscc) {
    Write-Host "==> Inno Setup détecté ($CandidateIscc) : création de l'installateur..." -ForegroundColor Cyan
    & $CandidateIscc "/DMyAppVersion=$Version" (Join-Path $PSScriptRoot "linguae-magister.iss")
    if ($LASTEXITCODE -ne 0) {
        throw "Échec de la compilation Inno Setup (code $LASTEXITCODE)"
    }
    Write-Host "==> Installateur Windows créé dans dist\" -ForegroundColor Green
} else {
    Write-Warning "Inno Setup 6 (ISCC.exe) non trouvé localement. Seule l'archive ZIP a été générée."
    Write-Warning "Pour générer l'installateur .exe en local : winget install JRSoftware.InnoSetup"
}

# 3. Générer SHA256SUMS.txt (format standard GNU compatible avec le vérificateur intégré)
$SumsPath = Join-Path $DistDir "SHA256SUMS.txt"
$Lines = @()
Get-ChildItem -Path $DistDir -File | Where-Object { $_.Name -ne "SHA256SUMS.txt" } | Sort-Object Name | ForEach-Object {
    $Hash = (Get-FileHash -Path $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    $Lines += "$Hash  $($_.Name)"
}
[System.IO.File]::WriteAllLines($SumsPath, $Lines)
Write-Host "==> Empreintes SHA-256 écrites dans dist\SHA256SUMS.txt :" -ForegroundColor Green
Get-Content $SumsPath
