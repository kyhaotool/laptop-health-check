# Signs Windows binaries/installers using signtool.
# Requires Windows SDK (signtool) and a code-signing certificate.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File packaging/windows/sign-release.ps1 `
#     -PfxPath cert.pfx -PfxPassword "..." -FilePath dist\LaptopHealthCheck-Setup.exe

param(
    [Parameter(Mandatory=$true)][string]$PfxPath,
    [Parameter(Mandatory=$true)][string]$PfxPassword,
    [Parameter(Mandatory=$true)][string]$FilePath,
    [string]$TimestampUrl = "http://timestamp.digicert.com"
)

$ErrorActionPreference = "Stop"

$signtool = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName

if (-not $signtool) {
    throw "signtool.exe not found. Install Windows SDK."
}

& $signtool sign /fd SHA256 /f $PfxPath /p $PfxPassword /tr $TimestampUrl /td SHA256 $FilePath
if ($LASTEXITCODE -ne 0) { throw "signtool sign failed" }

& $signtool verify /pa $FilePath
Write-Host "Signed: $FilePath"