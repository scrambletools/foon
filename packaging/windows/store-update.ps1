# Points foon's Microsoft Store listing at a release's MSIs, in two steps
# with the owner's approval between them, as
# .github/workflows/microsoft-store.yml runs it:
#
#   store-update.ps1 -Prepare v0.8.0 -Packages packages.json
#   store-update.ps1 -Submit -Packages packages.json
#
# Prepare only reads the Store. It takes the packages the Store has, which
# foon's first submission made by hand in Partner Center, changes only
# their addresses, so what was chosen there, such as the languages, stays,
# and writes them to the file. Submit sends that file and has the Store
# publish it once certified.
#
# It needs gh and Microsoft's msstore on the path, and signs in with the
# GitHub Actions job's OpenID Connect token, as the Entra application
# CLIENT_ID of TENANT_ID, for the app PRODUCT_ID of the Partner Center
# account SELLER_ID.
param(
    [Parameter(Mandatory, ParameterSetName = 'Prepare')] [string] $Prepare,
    [Parameter(Mandatory, ParameterSetName = 'Submit')] [switch] $Submit,
    [Parameter(Mandatory)] [string] $Packages
)
$ErrorActionPreference = 'Stop'
# Exit codes are checked below, each with a message of its own.
$PSNativeCommandUseErrorActionPreference = $false

foreach ($name in 'TENANT_ID', 'CLIENT_ID', 'SELLER_ID', 'PRODUCT_ID') {
    if (-not [Environment]::GetEnvironmentVariable($name)) { throw "$name is not set; see docs/RELEASING.md" }
}
$product = [guid] $env:PRODUCT_ID

# Runs msstore with a fresh token, as GitHub's last only minutes, and
# returns what it prints.
function Invoke-Store {
    $token = Invoke-RestMethod "$env:ACTIONS_ID_TOKEN_REQUEST_URL&audience=api://AzureADTokenExchange" `
        -Headers @{ Authorization = "bearer $env:ACTIONS_ID_TOKEN_REQUEST_TOKEN" }
    Write-Host "::add-mask::$($token.value)"
    $env:MSSTORE_CLIENT_ASSERTION = $token.value
    msstore @args
    if ($LASTEXITCODE) { throw "msstore $($args[0..1] -join ' ') failed with $LASTEXITCODE" }
}

function Connect-Store {
    Invoke-Store reconfigure --tenantId $env:TENANT_ID --clientId $env:CLIENT_ID --sellerId $env:SELLER_ID --clientAssertion | Out-Host
}

if ($Submit) {
    if (-not (Test-Path $Packages)) { throw "No $Packages to submit" }
    Get-Content $Packages | Out-Host
    Connect-Store
    Invoke-Store submission update $product $Packages | Out-Host
    Invoke-Store submission publish $product | Out-Host
    Write-Host '::notice::Sent to the Microsoft Store; Partner Center shows its certification'
    return
}

# The published release's MSIs, by the architecture the Store calls them.
if ($Prepare -notmatch '^v\d+\.\d+\.\d+$') { throw "$Prepare is not a release's tag" }
$version = $Prepare.Substring(1)
$release = gh api "repos/$env:GITHUB_REPOSITORY/releases/tags/$Prepare" | ConvertFrom-Json
if ($LASTEXITCODE) { throw "No published release $Prepare" }
$urls = @{}
foreach ($arch in 'x64', 'arm64') {
    $asset = @($release.assets | Where-Object name -EQ "foon-$version-$arch.msi")
    if ($asset.Count -ne 1) { throw "$Prepare has no foon-$version-$arch.msi" }
    $urls[$arch] = $asset[0].browser_download_url
}

Connect-Store
$draft = Invoke-Store submission get $product | Out-String | ConvertFrom-Json
foreach ($package in $draft.Packages) {
    $arch = "$($package.Architectures)".ToLower()
    if (-not $urls.ContainsKey($arch)) { throw "The Store has a package for '$arch', which foon's releases don't" }
    $package.PackageUrl = $urls[$arch]
    # The Store gives the packages new ids as it replaces them.
    $package.PSObject.Properties.Remove('PackageId')
}
$archs = @($draft.Packages | ForEach-Object { "$($_.Architectures)".ToLower() } | Sort-Object)
if (($archs -join ' ') -ne 'arm64 x64') {
    throw "The Store has packages for '$archs', not one for x64 and one for arm64; fix them in Partner Center"
}
$folder = Split-Path $Packages
if ($folder) { New-Item -ItemType Directory -Force $folder | Out-Null }
@{ Packages = @($draft.Packages) } | ConvertTo-Json -Depth 10 | Set-Content -Encoding utf8NoBOM $Packages
Get-Content $Packages | Out-Host
