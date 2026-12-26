# Recreates artifacts/yaqoot-medical/src-tauri/webview2-fixed-109 (WebView2 Runtime 109.0.1518.140 x64,
# the last version that supports Windows 7/8/8.1) from the official Microsoft Update Catalog package.
# Requires 7-Zip (uses Chocolatey's bundled 7z.exe if 7z is not on PATH).
$ErrorActionPreference = 'Stop'
$url  = 'https://catalog.s.download.windowsupdate.com/c/msdownload/update/software/updt/2023/09/microsoftedgestandaloneinstallerx64_1c890b4b8dd6b7c93da98ebdc08ecdc5e30e50cb.exe'
$sha1 = '1C890B4B8DD6B7C93DA98EBDC08ECDC5E30E50CB'
$dest = Join-Path $PSScriptRoot '..\artifacts\yaqoot-medical\src-tauri\webview2-fixed-109'
$work = Join-Path $env:TEMP 'yaqoot-wv2-109'

$sevenZip = (Get-Command 7z -ErrorAction SilentlyContinue).Source
if (-not $sevenZip) { $sevenZip = 'C:\ProgramData\chocolatey\tools\7z.exe' }
if (-not (Test-Path $sevenZip)) { throw '7-Zip not found' }

New-Item -ItemType Directory -Force $work | Out-Null
$pkg = Join-Path $work 'wv2_109_140_x64.exe'
if (-not (Test-Path $pkg)) { Invoke-WebRequest $url -OutFile $pkg -UseBasicParsing }
if ((Get-FileHash $pkg -Algorithm SHA1).Hash -ne $sha1) { throw 'SHA1 mismatch' }
$sig = Get-AuthenticodeSignature $pkg
if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notlike 'CN=Microsoft Corporation*') { throw 'Bad signature' }

& $sevenZip e -y "-o$work" $pkg 'MicrosoftEdge_X64_109.0.1518.140.exe.*' | Out-Null
$inner = Get-ChildItem $work -Filter 'MicrosoftEdge_X64_109*' | Select-Object -First 1
& $sevenZip e -y "-o$work" $inner.FullName 'MSEDGE.7z' | Out-Null
& $sevenZip x -y "-o$work\MSEDGE" "$work\MSEDGE.7z" | Out-Null

if (Test-Path $dest) { Remove-Item -Recurse -Force $dest }
Copy-Item -Recurse "$work\MSEDGE\Chrome-bin\109.0.1518.140" $dest
Write-Host "WebView2 109 fixed runtime ready at $dest"
