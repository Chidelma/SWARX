$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Invoke-WindowsGates {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    $env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
    $env:DOTNET_NOLOGO = '1'
    Invoke-Step 'bridge' { powershell -ExecutionPolicy Bypass -File scripts\windows-bridge.ps1 }
    Invoke-Step 'format' { dotnet format whitespace apps\windows --folder --verify-no-changes --exclude apps\windows\StatsBridge\Generated }
    Invoke-Step 'test' { dotnet test --project apps\windows\StatsKit.Tests\StatsKit.Tests.csproj -c Debug }
    Invoke-Step 'build' { dotnet build apps\windows\Stats\Stats.csproj -c Debug -r win-arm64 -p:Platform=ARM64 }
}

Invoke-WindowsGates
