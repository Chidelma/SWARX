$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Get-TargetDirectory {
    param([string]$Root)
    if ($env:CARGO_TARGET_DIR) { return $env:CARGO_TARGET_DIR }
    Join-Path $Root 'target'
}

function Invoke-WindowsBridge {
    $root = Split-Path -Parent $PSScriptRoot
    Set-Location $root
    $library = Join-Path (Get-TargetDirectory $root) 'debug\swarx_ffi.dll'
    $output = Join-Path $root 'apps\windows\SwarxBridge\Generated'
    cargo build -p swarx-ffi --locked
    Assert-Success 'cargo build of swarx-ffi'
    Remove-Item -Recurse -Force $output -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force (Join-Path $output 'native') | Out-Null
    cargo run --locked --manifest-path tools\uniffi-bindgen-cs\Cargo.toml -- --library $library --out-dir $output --config crates\swarx-ffi\uniffi.toml
    Assert-Success 'uniffi-bindgen-cs'
    Copy-Item $library (Join-Path $output 'native\swarx_ffi.dll')
}

Invoke-WindowsBridge
