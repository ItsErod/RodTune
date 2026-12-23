param(
    [switch]$Upload,
    [string]$Tag
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$sdk = dotnet --version
Write-Host "Using .NET SDK $sdk"
$sdkMajor = 0
if (-not [int]::TryParse(($sdk -split '\.')[0], [ref]$sdkMajor) -or $sdkMajor -lt 8) {
    throw "RodTune helper builds need .NET SDK 8 or newer. The helper still targets net8.0."
}

dotnet restore RodTune.sln
dotnet test RodTune.sln -c Release
dotnet publish helper/RodTune.Helper.csproj `
    -c Release `
    -r win-x64 `
    --self-contained true `
    -p:PublishSingleFile=true `
    -p:IncludeNativeLibrariesForSelfExtract=true `
    -p:EnableCompressionInSingleFile=true `
    -p:PublishReadyToRun=true `
    -p:DebugType=none `
    -o publish

$exe = Join-Path $root "publish\RodTune-Helper.exe"
if (-not (Test-Path $exe)) {
    throw "RodTune-Helper.exe was not produced."
}

$hash = Get-FileHash -Algorithm SHA256 $exe
Write-Host "Output: $exe"
Write-Host "SHA256: $($hash.Hash)"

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

    $assets = @($exe)
    if (Test-Path $webZip) { $assets += $webZip }

    $existing = gh release view $Tag 2>$null
    if ($LASTEXITCODE -eq 0) {
        gh release upload $Tag @assets --clobber
    } else {
        gh release create $Tag @assets --title $Tag --generate-notes
    }
}
