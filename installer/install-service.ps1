
# ============================================
# RUST REMOTE SECURITY
# WINDOWS AGENT SERVICE INSTALLER
# ============================================

$ErrorActionPreference = "Stop"

$serviceName = "RustRemoteSecurityAgent"
$displayName = "Rust Remote Security Agent"
$description = "Background endpoint monitoring agent for Rust Remote Security."

$sourceExe = Join-Path $PSScriptRoot "..\target\release\rust_remote_security.exe"

$installDirectory = Join-Path $env:ProgramFiles "RustRemoteSecurity"
$installedExe = Join-Path $installDirectory "rust_remote_security.exe"

Write-Host ""
Write-Host "============================================"
Write-Host "     RUST REMOTE SECURITY INSTALLER"
Write-Host "============================================"
Write-Host ""

# Check administrator privileges.
$principal = New-Object Security.Principal.WindowsPrincipal(
    [Security.Principal.WindowsIdentity]::GetCurrent()
)

$isAdmin = $principal.IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator
)

if (-not $isAdmin) {
    throw "Please run PowerShell as Administrator."
}

# Verify the release executable.
if (-not (Test-Path $sourceExe)) {
    throw "Release executable not found: $sourceExe. Run cargo build --release first."
}

# Prevent accidental duplicate installation.
$existingService = Get-Service -Name $serviceName -ErrorAction SilentlyContinue

if ($existingService) {
    throw "The service already exists. Uninstall it before reinstalling."
}

Write-Host "[1/4] Preparing installation directory..."

New-Item -ItemType Directory -Force -Path $installDirectory | Out-Null

Write-Host "[2/4] Copying agent executable..."

Copy-Item -Path $sourceExe -Destination $installedExe -Force

Write-Host "[3/4] Registering Windows service..."

$binaryPath = "`"$installedExe`" --service"

New-Service `
    -Name $serviceName `
    -BinaryPathName $binaryPath `
    -DisplayName $displayName `
    -Description $description `
    -StartupType Automatic | Out-Null

Write-Host "[4/4] Starting agent service..."

Start-Service -Name $serviceName

$service = Get-Service -Name $serviceName

Write-Host ""
Write-Host "============================================"
Write-Host "       INSTALLATION COMPLETED"
Write-Host "============================================"
Write-Host ""
Write-Host "Service Name : $serviceName"
Write-Host "Display Name : $displayName"
Write-Host "Executable   : $installedExe"
Write-Host "Status       : $($service.Status)"
Write-Host ""
