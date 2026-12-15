$ErrorActionPreference = 'Stop'

function Invoke-Step {
    param([string]$Name, [scriptblock]$Command)
    Write-Output "=== $Name $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
    & $Command
    $status = $LASTEXITCODE
    Write-Output "=== $Name rc=$status"
    if ($status -ne 0) { exit $status }
}

function Invoke-Gates {
    Invoke-Step 'fmt' { cargo fmt --all --check }
    Invoke-Step 'clippy' { cargo clippy --workspace --all-targets --locked -- -D warnings }
    Invoke-Step 'test' { cargo nextest run --workspace --locked --no-fail-fast }
    $env:RUSTDOCFLAGS = '-D warnings'
    Invoke-Step 'doc' { cargo doc --workspace --no-deps --locked }
}

Invoke-Gates
