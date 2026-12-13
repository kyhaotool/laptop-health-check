# Creates a self-signed code-signing certificate for local/testing use.
# NOTE: Self-signed certs are NOT trusted by Windows SmartScreen until installed.
# For public trust, use a real code-signing certificate from a CA.

param(
    [string]$Subject = "CN=kyhaotool Laptop Health Check",
    [string]$PfxPath = "$PSScriptRoot\laptop-health-check-signing.pfx",
    [string]$CerPath = "$PSScriptRoot\laptop-health-check-signing.cer",
    [string]$Password = ""
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($Password)) {
    $sec = Read-Host -AsSecureString "Enter PFX password"
} else {
    $sec = ConvertTo-SecureString -String $Password -Force -AsPlainText
}

$cert = New-SelfSignedCertificate `
    -Type CodeSigningCert `
    -Subject $Subject `
    -CertStoreLocation Cert:\CurrentUser\My `
    -NotAfter (Get-Date).AddYears(3) `
    -KeyAlgorithm RSA `
    -KeyLength 3072 `
    -HashAlgorithm SHA256

Export-PfxCertificate -Cert $cert -FilePath $PfxPath -Password $sec | Out-Null
Export-Certificate -Cert $cert -FilePath $CerPath | Out-Null

Write-Host "Created:"
Write-Host "  PFX: $PfxPath"
Write-Host "  CER: $CerPath"
Write-Host ""
Write-Host "To trust on this machine (Admin):"
Write-Host "  Import-Certificate -FilePath `"$CerPath`" -CertStoreLocation Cert:\LocalMachine\TrustedPublisher"
Write-Host "  Import-Certificate -FilePath `"$CerPath`" -CertStoreLocation Cert:\LocalMachine\Root"