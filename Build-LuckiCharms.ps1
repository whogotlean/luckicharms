# Run from a fresh PowerShell session on Windows x64 with Rust 1.98.1 MSVC and VS C++ tools.
param([string]$AgilityPackage, [string]$Output = (Join-Path $PSScriptRoot 'target\public'))
$ErrorActionPreference = 'Stop'
$Output = [IO.Path]::GetFullPath($Output)
New-Item -ItemType Directory -Path $Output -Force | Out-Null
$work = Join-Path $Output 'work'
New-Item -ItemType Directory -Path $work -Force | Out-Null
if (!$AgilityPackage) {
    $AgilityPackage = Join-Path $work 'microsoft.direct3d.d3d12.1.620.2.nupkg'
    Invoke-WebRequest 'https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg' -OutFile $AgilityPackage
}
if ((Get-FileHash -LiteralPath $AgilityPackage).Hash -ne '70489669C2BBEAF318B62D72B0AC3E753D521387BFC848C9763791C4E920BFCC') { throw 'Agility package SHA256 mismatch' }
tar.exe -xf $AgilityPackage -C $work LICENSE.txt 'distributable files.txt' build/native/bin/x64/D3D12Core.dll
if ($LASTEXITCODE) { throw 'Agility package extraction failed' }
$sdk = Join-Path $work 'build\native\bin\x64'
if ((Get-AuthenticodeSignature "$sdk\D3D12Core.dll").Status -ne 'Valid') { throw 'Invalid D3D12 signature' }
Copy-Item "$work\LICENSE.txt" "$sdk\microsoft-d3d12-license.txt" -Force
$env:CARGO_PROFILE_RELEASE_DEBUG = '0'
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$HOME=developer","--remap-path-prefix=$PSScriptRoot=build","--remap-path-prefix=$work=build") -join [char]31
$env:SUSPECT_NATIVE_NATIVE_LIST = $null
$env:SUSPECT_NATIVE_EMBED_DLSS_DIR = $null
$env:SUSPECT_NATIVE_EMBED_DLSS5 = '0'
Push-Location "$PSScriptRoot\native"
try {
    $env:CARGO_TARGET_DIR = "$work\build-native"
    cargo build --locked --release -p suspect-native-maker
    if ($LASTEXITCODE) { throw 'Native build failed' }
} finally { Pop-Location }
Push-Location $PSScriptRoot
try {
    $env:SUSPECT_NATIVE_NATIVE_DIR = "$work\build-native\release"
    $env:SUSPECT_NATIVE_D3D12_DIR = $sdk
    $env:SUSPECT_NATIVE_BUILD = '0.1.0-beta.2'
    $env:CARGO_TARGET_DIR = "$work\build-launcher"
    cargo build --locked --release -p suspect-native
    if ($LASTEXITCODE) { throw 'Launcher build failed' }
    Copy-Item "$env:CARGO_TARGET_DIR\release\suspect-native.exe" "$Output\luckicharms.exe" -Force
    Copy-Item Play-Console.ps1,NATIVE-REVIEW.md,LICENSE,CREDITS.md,NOTICE.md,THIRD-PARTY-NOTICES.md,README.md,CHANGES.md -Destination $Output -Force
    Copy-Item "$sdk\microsoft-d3d12-license.txt" $Output -Force
    $notices = @(
        'assets/fonts/Inter-LICENSE.txt'
        'crates/suspect-coop/LICENSE-MIT'
        'crates/suspect-gpu/d3d12ma/LICENSE.txt'
        'crates/suspect-gpu/src/nis/LICENSE.txt'
        'crates/suspect-mp-relay/LICENSE-MIT'
        'crates/suspect-mp/LICENSE-MIT'
        'native/LICENSE'
        'native/crates/suspect-pc/shaders/nis/LICENSE.txt'
        'native/third-party/libdeflate-1.27/COPYING'
        'native/third-party/opus-1.5.2/COPYING'
        'native/truekeys/LICENSE'
        'native/truekeys/assets/kenney/License.txt'
    )
    foreach ($notice in $notices) {
        $dest = Join-Path "$Output\licenses" $notice
        New-Item -ItemType Directory -Path (Split-Path $dest) -Force | Out-Null
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot $notice) -Destination $dest -Force
    }
    Get-FileHash "$Output\luckicharms.exe"
} finally { Pop-Location }
