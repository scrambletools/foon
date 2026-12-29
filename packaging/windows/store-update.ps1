# Points foon's Microsoft Store listing at a release's MSIs, and submits
# it. .github/workflows/microsoft-store.yml runs it:
#
#   store-update.ps1 -Tag v0.8.0 -Product GUID -Out store [-Submit]
#
# It takes the packages the Store has, which foon's first submission made
# by hand in Partner Center, and changes only their addresses, so what was
# chosen there, such as the languages, stays. Without -Submit it only
# writes them to Out\packages.json. It needs gh and Microsoft's msstore on
# the path, and signs in with the GitHub Actions job's OpenID Connect
# token, as the Entra application CLIENT_ID of TENANT_ID, for the Partner
# Center account SELLER_ID.
param(
    [Parameter(Mandatory)] [string] $Tag,
    [Parameter(Mandatory)] [guid] $Product,
    [Parameter(Mandatory)] [string] $Out,
    [switch] $Submit
)
$ErrorActionPreference = 'Stop'
# Exit codes are checked below, each with a message of its own.
$PSNativeCommandUseErrorActionPreference = $false

if ($Tag -notmatch '^v\d+\.\d+\.\d+$') { throw "$Tag is not a release's tag" }
foreach ($name in 'TENANT_ID', 'CLIENT_ID', 'SELLER_ID') {
    if (-not [Environment]::GetEnvironmentVariable($name)) { throw "$name is not set; see docs/RELEASING.md" }
}
$version = $Tag.Substring(1)
New-Item -ItemType Directory -Force $Out | Out-Null

# The published release's MSIs, by the architecture the Store calls them.
$release = gh api "repos/$env:GITHUB_REPOSITORY/releases/tags/$Tag" | ConvertFrom-Json
if ($LASTEXITCODE) { throw "No published release $Tag" }
$urls = @{}
foreach ($arch in 'x64', 'arm64') {
    $asset = @($release.assets | Where-Object name -EQ "foon-$version-$arch.msi")
    if ($asset.Count -ne 1) { throw "$Tag has no foon-$version-$arch.msi" }
    $urls[$arch] = $asset[0].browser_download_url
}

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

Invoke-Store reconfigure --tenantId $env:TENANT_ID --clientId $env:CLIENT_ID --sellerId $env:SELLER_ID --clientAssertion | Out-Host

$draft = Invoke-Store submission get $Product | Out-String | ConvertFrom-Json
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
$file = Join-Path $Out 'packages.json'
@{ Packages = @($draft.Packages) } | ConvertTo-Json -Depth 10 | Set-Content -Encoding utf8NoBOM $file
Get-Content $file | Out-Host

if (-not $Submit) {
    Write-Host 'Not submitted'
    return
}
Invoke-Store submission update $Product $file | Out-Host
Invoke-Store submission publish $Product | Out-Host
Write-Host "::notice::Sent $Tag to the Microsoft Store; Partner Center shows its certification"
