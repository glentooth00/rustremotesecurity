
# ============================================
# RUST REMOTE SECURITY
# WINDOWS AGENT SERVICE UNINSTALLER
# ============================================

$ErrorActionPreference = "Stop"

$serviceName = "RustRemoteSecurityAgent"
$installDirectory = Join-Path $env:ProgramFiles "RustRemoteSecurity"

Write-Host ""
Write-Host "============================================"
Write-Host "    RUST REMOTE SECURITY UNINSTALLER"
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

# Check if service exists.
$service = Get-Service -Name $serviceName -ErrorAction SilentlyContinue

if (-not $service) {
    Write-Host "Agent service is not installed."
}
else {
    Write-Host "[1/3] Stopping agent service..."

    if ($service.Status -ne "Stopped") {
        Stop-Service -Name $serviceName -Force
        $service.WaitForStatus(
            [System.ServiceProcess.ServiceControllerStatus]::Stopped,
            [TimeSpan]::FromSeconds(30)
        )
    }

    Write-Host "[2/3] Removing Windows service..."

    & sc.exe delete $serviceName

    if ($LASTEXITCODE -ne 0) {
        throw "Windows could not remove the service."
    }
}

Write-Host "[3/3] Removing installed agent files..."

if (Test-Path $installDirectory) {
    Remove-Item -Path $installDirectory -Recurse -Force
}

Write-Host ""
Write-Host "============================================"
Write-Host "       UNINSTALLATION COMPLETED"
Write-Host "============================================"
Write-Host ""
