$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Get-TargetDirectory {
    param([string]$Root)
    if ($env:CARGO_TARGET_DIR) { return $env:CARGO_TARGET_DIR }
    Join-Path $Root 'target'
}

function Get-WorkspaceVersion {
    param([string]$Root)
    $line = Select-String -Path (Join-Path $Root 'Cargo.toml') -Pattern '^version = "(.+)"' | Select-Object -First 1
    $line.Matches[0].Groups[1].Value
}

function Invoke-WindowsPackage {
    $root = Split-Path -Parent $PSScriptRoot
    Set-Location $root
    $version = Get-WorkspaceVersion $root
    $library = Join-Path (Get-TargetDirectory $root) 'release\stats_ffi.dll'
    $publish = Join-Path $root 'dist\windows\Stats'
    $archive = Join-Path $root "dist\Stats-$version-windows-arm64.zip"
    Remove-Item -Recurse -Force $publish, $archive -ErrorAction SilentlyContinue
    Invoke-Step 'release-library' { cargo build -p stats-ffi --release --locked }
    Invoke-Step 'publish' { dotnet publish apps\windows\Stats\Stats.csproj -c Release -r win-arm64 -p:Platform=ARM64 "-p:StatsNativeLibrary=$library" -o $publish }
    Invoke-Step 'archive' { Compress-Archive -Path "$publish\*" -DestinationPath $archive }
    Get-Item $archive | Format-List Name, Length
}

Invoke-WindowsPackage
