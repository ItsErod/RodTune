param(
    [switch]$Upload,
    [string]$Tag
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Invoke-Native {
    $FilePath = [string]$args[0]
    $ArgumentList = @($args | Select-Object -Skip 1)
    & $FilePath @ArgumentList
    if ($LASTEXITCODE -ne 0) {
        throw "$FilePath failed with exit code $LASTEXITCODE."
    }
}

function Test-GhRelease {
    param([Parameter(Mandatory = $true)][string]$ReleaseTag)
    $previous = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        $null = & gh release view $ReleaseTag --json tagName 2>&1
        return ($LASTEXITCODE -eq 0)
    } finally {
        $ErrorActionPreference = $previous
    }
}

$product = Get-Content (Join-Path $root "product.json") -Raw | ConvertFrom-Json
$exeName = [string]$product.exeName
$cargoBin = [System.IO.Path]::GetFileNameWithoutExtension($exeName)

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "$($product.name) helper builds need the Rust toolchain. Install it from https://rustup.rs and reopen PowerShell."
}

Write-Host "Using $(rustc --version)"
Invoke-Native cargo test --manifest-path helper-rs/Cargo.toml
Invoke-Native cargo build --manifest-path helper-rs/Cargo.toml --release

$built = Join-Path $root "helper-rs\target\release\$exeName"
if (-not (Test-Path $built)) {
    throw "$exeName was not produced."
}
$setupBuilt = Join-Path $root "helper-rs\target\release\FPSTune-Setup.exe"
if (-not (Test-Path $setupBuilt)) {
    throw "FPSTune-Setup.exe was not produced."
}

$publish = Join-Path $root "publish"
New-Item -ItemType Directory -Force -Path $publish | Out-Null
$exe = Join-Path $publish $exeName
Copy-Item $built $exe -Force
$setup = Join-Path $publish "FPSTune-Setup.exe"
Copy-Item $setupBuilt $setup -Force

$hash = Get-FileHash -Algorithm SHA256 $exe
$shaFile = Join-Path $publish "$exeName.sha256"
[System.IO.File]::WriteAllText($shaFile, $hash.Hash.ToUpperInvariant())
$setupHash = Get-FileHash -Algorithm SHA256 $setup
$setupShaFile = Join-Path $publish "FPSTune-Setup.exe.sha256"
[System.IO.File]::WriteAllText($setupShaFile, $setupHash.Hash.ToUpperInvariant())
Write-Host "Output: $exe"
Write-Host "SHA256: $($hash.Hash)"
Write-Host "Size bytes: $((Get-Item $exe).Length)"
Write-Host "Setup: $setup"
Write-Host "Setup size bytes: $((Get-Item $setup).Length)"

if ($Upload) {
    if ([string]::IsNullOrWhiteSpace($Tag)) {
        throw "Pass -Tag vX.Y.Z when using -Upload."
    }
    if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
        throw "GitHub CLI (gh) is required for -Upload."
    }
    $webZip = Join-Path $root "RodTune-web.zip"
    if (Test-Path (Join-Path $root "web\dist")) {
        if (Test-Path $webZip) { Remove-Item $webZip -Force }
        Compress-Archive -Path (Join-Path $root "web\dist\*") -DestinationPath $webZip -Force
    }
    $assets = @($exe, $shaFile, $setup, $setupShaFile)
    if (Test-Path $webZip) { $assets += $webZip }
    if (Test-GhRelease -ReleaseTag $Tag) {
        Invoke-Native gh release upload $Tag @assets --clobber
    } else {
        Invoke-Native gh release create $Tag @assets --title $Tag --generate-notes
    }
}
