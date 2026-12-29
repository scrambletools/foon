# Packages a release's MSIs again as one MSIX bundle for the Microsoft
# Store, which charges for MSIX packages only. The programs inside are the
# MSIs' own, signed as they are; the Store signs the package.
#
#   packaging\windows\msix.ps1 -Version 0.8.0 -Msi packages -Out out `
#       [-Name ... -Publisher 'CN=...' -PublisherName ...]
#
# Msi holds foon-VERSION-x64.msi and foon-VERSION-arm64.msi. The identity
# is the one Partner Center shows under Product identity; without it the
# package is only good for trying. Needs the Windows SDK.
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Msi,
    [Parameter(Mandatory)] [string] $Out,
    [string] $Name = 'ScrambleTools.foon.Trial',
    [string] $Publisher = 'CN=foon trial',
    [string] $PublisherName = 'Scramble Tools'
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = (Resolve-Path (Join-Path $here '..\..')).Path
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path

# The Store takes no version that starts with 0 and keeps the fourth part
# for itself, so the first part is one more than foon's: 0.8.0 is 1.8.0.0.
if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)$') { throw "$Version is not a release's version" }
$packageVersion = "$([int] $Matches[1] + 1).$($Matches[2]).$($Matches[3]).0"

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object { [version] $_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'The Windows SDK is not installed' }
function Invoke-Sdk([string] $tool) {
    & (Join-Path $sdk.Directory.FullName $tool) @args | Out-Host
    if ($LASTEXITCODE) { throw "$tool $($args[0]) failed with $LASTEXITCODE" }
}

# English first, as the default, then the others foon speaks.
$languages = @('en-US') + @(Get-ChildItem (Join-Path $root 'i18n') -Directory |
    Where-Object { (Test-Path (Join-Path $_.FullName 'foon.ftl')) -and $_.Name -ne 'en' } | ForEach-Object Name)
$resources = ($languages | ForEach-Object { "    <Resource Language=`"$_`" />" }) -join "`n"

$work = Join-Path ([System.IO.Path]::GetTempPath()) "foon-msix-$PID"
$packages = Join-Path $work 'packages'
New-Item -ItemType Directory -Force $packages | Out-Null
try {
    foreach ($arch in 'x64', 'arm64') {
        $installer = (Resolve-Path (Join-Path $Msi "foon-$Version-$arch.msi")).Path
        # An administrative install only unpacks the files.
        $unpacked = Join-Path $work "msi-$arch"
        $run = Start-Process msiexec.exe -ArgumentList '/a', "`"$installer`"", '/qn', "TARGETDIR=`"$unpacked`"" -Wait -PassThru
        if ($run.ExitCode) { throw "Unpacking $installer failed with $($run.ExitCode)" }
        $program = @(Get-ChildItem $unpacked -Recurse -Filter foon.exe)
        if ($program.Count -ne 1) { throw "$installer holds $($program.Count) foon.exe" }

        $layout = Join-Path $work $arch
        Copy-Item $program[0].Directory.FullName $layout -Recurse
        New-Item -ItemType Directory (Join-Path $layout 'msix') | Out-Null
        Copy-Item (Join-Path $here 'msix\*.png') (Join-Path $layout 'msix')
        $manifest = Get-Content -Raw (Join-Path $here 'msix\AppxManifest.xml')
        $values = @{
            NAME = $Name; PUBLISHER = $Publisher; PUBLISHER_NAME = $PublisherName
            VERSION = $packageVersion; ARCH = $arch
        }
        foreach ($key in $values.Keys) {
            $manifest = $manifest.Replace("@$key@", [System.Security.SecurityElement]::Escape($values[$key]))
        }
        $manifest.Replace('@LANGUAGES@', $resources) | Set-Content -Encoding utf8NoBOM (Join-Path $layout 'AppxManifest.xml')

        # The index Windows picks the pictures' sizes from, in one file.
        $config = Join-Path $work "priconfig-$arch.xml"
        Invoke-Sdk makepri.exe createconfig /cf $config /dq en-US /o
        [xml] $settings = Get-Content -Raw $config
        $split = $settings.SelectSingleNode('/resources/packaging')
        if ($split) { $split.ParentNode.RemoveChild($split) | Out-Null }
        $settings.Save($config)
        Invoke-Sdk makepri.exe new /pr $layout /cf $config /of (Join-Path $layout 'resources.pri') /o

        Invoke-Sdk makeappx.exe pack /d $layout /p (Join-Path $packages "foon-$Version-$arch.msix") /o
    }
    Invoke-Sdk makeappx.exe bundle /d $packages /p (Join-Path $Out "foon-$Version.msixbundle") /bv $packageVersion /o
} finally {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}
Get-ChildItem $Out
