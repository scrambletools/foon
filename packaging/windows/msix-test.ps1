# Installs foon's MSIX bundle as the Microsoft Store would, starts foon
# from it and removes it. It signs a copy with a certificate made for the
# run, which it has this Windows trust until it is done, as the Store's own
# signature comes only from the Store. For a throwaway Windows, as an
# administrator:
#
#   packaging\windows\msix-test.ps1 -Bundle foon-0.8.0.msixbundle -Version 0.8.0
param(
    [Parameter(Mandatory)] [string] $Bundle,
    [Parameter(Mandatory)] [string] $Version
)
$ErrorActionPreference = 'Stop'
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" |
    Sort-Object { [version] $_.Directory.Parent.Name } | Select-Object -Last 1
$copy = Join-Path ([System.IO.Path]::GetTempPath()) 'foon-try.msixbundle'
Copy-Item $Bundle $copy

# The certificate has to name the package's own publisher.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::OpenRead((Resolve-Path $copy).Path)
try {
    $reader = [System.IO.StreamReader]::new($zip.GetEntry('AppxMetadata/AppxBundleManifest.xml').Open())
    [xml] $manifest = $reader.ReadToEnd()
    $reader.Dispose()
} finally { $zip.Dispose() }
$identity = $manifest.Bundle.Identity
Write-Host "$($identity.Name) $($identity.Version), from $($identity.Publisher)"

$certificate = New-SelfSignedCertificate -Type Custom -Subject $identity.Publisher -KeyUsage DigitalSignature `
    -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddDays(1) `
    -TextExtension '2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}'
$public = Join-Path ([System.IO.Path]::GetTempPath()) 'foon-try.cer'
Export-Certificate -Cert $certificate -FilePath $public | Out-Null
$trusted = Import-Certificate -FilePath $public -CertStoreLocation Cert:\LocalMachine\TrustedPeople
try {
    & $sdk.FullName sign /fd SHA256 /sha1 $certificate.Thumbprint $copy
    if ($LASTEXITCODE) { throw "signtool failed with $LASTEXITCODE" }

    # Windows PowerShell has the Appx commands on every runner.
    powershell -NoProfile -Command "`$ErrorActionPreference = 'Stop'; Add-AppxPackage '$copy'"
    if ($LASTEXITCODE) { throw 'Installing the package failed' }
    $installed = powershell -NoProfile -Command "Get-AppxPackage '$($identity.Name)' | ConvertTo-Json -Depth 1" | ConvertFrom-Json
    if (-not $installed) { throw 'The package is not installed' }
    Write-Host "Installed $($installed.PackageFullName)"

    # Through its alias, so it runs as the package, not as a plain program.
    $alias = Join-Path $env:LOCALAPPDATA 'Microsoft\WindowsApps\foon.exe'
    $out = Join-Path ([System.IO.Path]::GetTempPath()) 'foon-version.txt'
    $run = Start-Process $alias -ArgumentList '--version' -Wait -PassThru -NoNewWindow -RedirectStandardOutput $out
    $said = "$(Get-Content -Raw $out)".Trim()
    Write-Host $said
    if ($run.ExitCode -ne 0 -or -not $said.StartsWith("foon $Version")) { throw "foon --version failed with $($run.ExitCode)" }

    powershell -NoProfile -Command "`$ErrorActionPreference = 'Stop'; Get-AppxPackage '$($identity.Name)' | Remove-AppxPackage"
    if ($LASTEXITCODE) { throw 'Removing the package failed' }
    Write-Host 'foon installs, starts and is removed'
} finally {
    Remove-Item "Cert:\LocalMachine\TrustedPeople\$($trusted.Thumbprint)", "Cert:\CurrentUser\My\$($certificate.Thumbprint)" -ErrorAction SilentlyContinue
}
