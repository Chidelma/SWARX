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

function Assert-BundledRuntime {
    param([string]$Folder)
    $runtime = Join-Path $Folder 'coreclr.dll'
    if (-not (Test-Path $runtime)) {
        Write-Output "The package has no .NET runtime ($runtime is missing), so it would not start on a PC without .NET."
        $global:LASTEXITCODE = 1
    }
}

function Invoke-WindowsPackage {
    $root = Split-Path -Parent $PSScriptRoot
    Set-Location $root
    $version = Get-WorkspaceVersion $root
    $library = Join-Path (Get-TargetDirectory $root) 'release\swarx_ffi.dll'
    $publish = Join-Path $root 'dist\windows\Swarx'
    $archive = Join-Path $root "dist\Swarx-$version-windows-arm64.zip"
    Remove-Item -Recurse -Force $publish, $archive -ErrorAction SilentlyContinue
    Invoke-Step 'release-library' { cargo build -p swarx-ffi --release --locked }
    Invoke-Step 'publish' { dotnet publish apps\windows\Swarx\Swarx.csproj -c Release -r win-arm64 --self-contained -p:Platform=ARM64 "-p:SwarxNativeLibrary=$library" -o $publish }
    Invoke-Step 'self-contained' { Assert-BundledRuntime $publish }
    Invoke-Step 'archive' { Compress-Archive -Path "$publish\*" -DestinationPath $archive }
    Get-Item $archive | Format-List Name, Length
}

Invoke-WindowsPackage
