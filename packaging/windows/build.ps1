# Packages a Windows build of foon as its MSI installer, with the FFmpeg
# DLLs foon.exe loads beside it and their license, as plaa's build.ps1
# does.
#
#   packaging\windows\build.ps1 -Version 0.1.0 -Source dist -Out out [-Arch arm64]
#
# Source holds foon.exe, the DLLs and FFmpeg's LICENSE.txt. Needs WiX 5
# and its UI and Util extensions:
#   dotnet tool install --global wix --version 5.0.2
#   wix extension add -g WixToolset.UI.wixext/5.0.2 WixToolset.Util.wixext/5.0.2
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Source,
    [Parameter(Mandatory)] [string] $Out,
    [ValidateSet('x64', 'arm64')] [string] $Arch = 'x64'
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Resolve-Path (Join-Path $here '..\..')
$Source = (Resolve-Path $Source).Path
New-Item -ItemType Directory -Force $Out | Out-Null

# The DLLs, in one component: their names change with FFmpeg's versions,
# and a major upgrade removes the old ones before the new go in.
$dlls = @(Get-ChildItem (Join-Path $Source '*.dll'))
if ($dlls.Count -eq 0) { throw "no DLLs in $Source" }
$files = ($dlls | ForEach-Object { "        <File Source=`"$($_.FullName)`" />" }) -join "`n"
$libraries = Join-Path ([System.IO.Path]::GetTempPath()) "foon-libraries-$PID.wxs"
@"
<Wix xmlns="http://wixtoolset.org/schemas/v4/wxs">
  <Fragment>
    <ComponentGroup Id="Libraries" Directory="INSTALLFOLDER">
      <Component Id="Libraries" Guid="c082b47b-d9e9-41a4-9ace-f3586f750ec5">
$files
        <File Id="FFmpegLicense" Source="$(Join-Path $Source 'LICENSE.txt')" Name="FFmpeg-LICENSE.txt" />
        <File Id="License" Source="$(Join-Path $root 'LICENSE')" Name="LICENSE.txt" />
        <File Id="ThirdParty" Source="$(Join-Path $root 'docs\THIRD-PARTY.md')" Name="THIRD-PARTY.md" />
        <File Id="ThirdPartyLicenses" Source="$(Join-Path $root 'docs\THIRD-PARTY-LICENSES.txt')" />
        <File Id="ThirdPartyFFmpeg" Source="$(Join-Path $root 'docs\THIRD-PARTY-FFMPEG.txt')" />
        <File Id="FontLicense" Source="$(Join-Path $root 'packaging\licenses\OFL.txt')" Name="RobotoFlex-OFL.txt" />
        <File Id="IconLicense" Source="$(Join-Path $root 'packaging\licenses\LICENSE-MaterialSymbols.txt')" Name="LICENSE-MaterialSymbols.txt" />
        <RegistryValue Root="HKCU" Key="Software\Scramble Tools\foon" Name="Libraries" Type="integer" Value="1" KeyPath="yes" />
      </Component>
    </ComponentGroup>
  </Fragment>
</Wix>
"@ | Set-Content -Encoding UTF8 $libraries

$msi = Join-Path $Out "foon-$Version-$Arch.msi"
wix build (Join-Path $here 'foon.wxs') $libraries -arch $Arch -ext WixToolset.UI.wixext -ext WixToolset.Util.wixext `
    -d "Version=$Version" -d "Source=$Source" -o $msi
if ($LASTEXITCODE -ne 0) { throw "wix build failed" }
Remove-Item $libraries
# WiX's debug symbols are no use to people installing foon.
Remove-Item (Join-Path $Out '*.wixpdb') -ErrorAction SilentlyContinue

Get-ChildItem $Out
