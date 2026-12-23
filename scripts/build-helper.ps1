param(
    [switch]$Upload,
    [string]$Tag
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Tests target net8.0. Newer SDKs and runtimes, including a PC with only .NET 10, need roll-forward.
$env:DOTNET_ROLL_FORWARD = "LatestMajor"

# Simple (non-advanced) function on purpose: an advanced function binds leading dashes such as
# -o or -p:... as its own parameters, which breaks under Windows PowerShell 5.1.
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

$sdk = dotnet --version
Write-Host "Using .NET SDK $sdk"
$sdkMajor = 0
if (-not [int]::TryParse(($sdk -split '\.')[0], [ref]$sdkMajor) -or $sdkMajor -lt 8) {
    throw "RodTune helper builds need .NET SDK 8 or newer. The helper still targets net8.0."
}

Invoke-Native dotnet restore RodTune.sln
Invoke-Native dotnet test RodTune.sln -c Release
Invoke-Native dotnet publish helper/RodTune.Helper.csproj `
    -c Release `
    -r win-x64 `
    --self-contained true `
    -p:PublishSingleFile=true `
    -p:IncludeNativeLibrariesForSelfExtract=true `
    -p:EnableCompressionInSingleFile=true `
    -p:PublishReadyToRun=true `
    -p:DebugType=none `
    --output publish

$exe = Join-Path $root "publish\RodTune-Helper.exe"
if (-not (Test-Path $exe)) {
    throw "RodTune-Helper.exe was not produced."
}

$hash = Get-FileHash -Algorithm SHA256 $exe
$shaFile = Join-Path $root "publish\RodTune-Helper.exe.sha256"
[System.IO.File]::WriteAllText($shaFile, $hash.Hash.ToUpperInvariant())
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

    $assets = @($exe, $shaFile)
    if (Test-Path $webZip) { $assets += $webZip }

    if (Test-GhRelease -ReleaseTag $Tag) {
        Invoke-Native gh release upload $Tag @assets --clobber
    } else {
        Invoke-Native gh release create $Tag @assets --title $Tag --generate-notes
    }
}
