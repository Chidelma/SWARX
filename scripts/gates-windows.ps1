param([ValidateSet('win-x64', 'win-arm64')][string]$Runtime = 'win-arm64')

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\lib\steps.ps1"

function Invoke-WindowsGates {
    Set-Location (Split-Path -Parent $PSScriptRoot)
    $env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
    $env:DOTNET_NOLOGO = '1'
    Invoke-Step 'bridge' { powershell -ExecutionPolicy Bypass -File scripts\windows-bridge.ps1 }
    Invoke-Step 'format' { dotnet format whitespace apps\windows --folder --verify-no-changes --exclude apps\windows\SwarxBridge\Generated }
    Invoke-Step 'test' { dotnet test --project apps\windows\SwarxKit.Tests\SwarxKit.Tests.csproj -c Debug }
    $platform = @{ 'win-x64' = 'x64'; 'win-arm64' = 'ARM64' }[$Runtime]
    Invoke-Step 'build' { dotnet build apps\windows\Swarx\Swarx.csproj -c Debug -r $Runtime "-p:Platform=$platform" }
}

Invoke-WindowsGates
