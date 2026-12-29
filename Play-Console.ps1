# Optional, repeatable console comparisons. Does not change the normal launcher.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('series-s','series-x')][string]$Console,
    [string]$GameDir = $env:SUSPECT_NATIVE_GAME_DIR,
    [switch]$Preview
)
$ErrorActionPreference = 'Stop'
$Console = $Console.ToLowerInvariant()
$size = if ($Console -eq 'series-s') { '1920x1080' } else { '3840x2160' }
$settings = [ordered]@{
    SUSPECT_NATIVE_CONSOLE = $Console
    SUSPECT_NATIVE_RESOLUTION = $size
    SUSPECT_NATIVE_ASPECT = '16:9'
    SUSPECT_NATIVE_SUPERSAMPLING = 'off'
    SUSPECT_NATIVE_UPSCALER = 'off'
    SUSPECT_NATIVE_SHARPENING = 'off'
    SUSPECT_NATIVE_FRAME_GENERATION = 'off'
    SUSPECT_NATIVE_FRAME_WARP = 'off'
    SUSPECT_NATIVE_RR = 'off'
    SUSPECT_NATIVE_REFLEX = 'off'
    SUSPECT_NATIVE_DRAW_DISTANCE = '100%'
    SUSPECT_NATIVE_CROWD_DENSITY = '100%'
    SUSPECT_NATIVE_TRAFFIC_DENSITY = '100%'
    SUSPECT_NATIVE_TEXTURE_DETAIL = 'full'
    SUSPECT_NATIVE_RAY_TRACING = 'hardware'
    SUSPECT_NATIVE_PC_RENDER_RAYS = '1'
    SUSPECT_NATIVE_PC_RENDER_WAIT = '1'
    SUSPECT_NATIVE_FRAME_RATE = '30'
}
$start = New-Object System.Diagnostics.ProcessStartInfo
$start.UseShellExecute = $false
$start.FileName = Join-Path $PSScriptRoot 'luckicharms.exe'
$start.WorkingDirectory = $PSScriptRoot
foreach ($name in 'SUSPECT_NATIVE_PC_SCALE','SUSPECT_NATIVE_UPSCALER_SCALE','SUSPECT_NATIVE_PC_RENDER_SWAP') {
    $start.EnvironmentVariables.Remove($name)
}
foreach ($name in $settings.Keys) { $start.EnvironmentVariables[$name] = $settings[$name] }
if ($Preview) { return $settings }
if (!$GameDir) { throw 'Supply -GameDir or set SUSPECT_NATIVE_GAME_DIR.' }
$game = Get-Item -LiteralPath (Join-Path $GameDir 'game_scarlett_master.exe')
if ($game.PSIsContainer -or !(Test-Path -LiteralPath $start.FileName -PathType Leaf)) {
    throw 'Run this script beside the built luckicharms.exe with a compatible game directory.'
}
$start.Arguments = 'run "' + $game.FullName + '" --console ' + $Console
Write-Host "Lucki Charms | $Console | $size | title upscaler | 30 fps cap | no generated frames"
$p = [System.Diagnostics.Process]::Start($start)
try {
    $p.WaitForExit()
    if ($p.ExitCode -ne 0) { throw "Lucki Charms exited with code $($p.ExitCode)" }
} finally { $p.Dispose() }
