# Frees what building leaves behind in the folder Kislap is built in.
#
#   tools\tidy.ps1              frees it, and says how much that was
#   tools\tidy.ps1 -Look        only says what there is to free
#   tools\tidy.ps1 -TargetDir target     another folder than target-next (see below)
#
# Two things pile up there and are never taken away by cargo itself:
#
# - What the compiler keeps to build faster after a small change (the folders called
#   "incremental"). A new one is begun for every way the program is built, and the old
#   ones stay: in three days of work on 0.1.10 they came to 80 GB.
# - The programs of the tests. Every build of them leaves another, of some hundreds of
#   megabytes, beside the ones before.
#
# Neither is needed again: the next build takes a minute longer, once, and that is all.
# The programs that are handed out (kislap.exe in each folder) are not touched, and neither
# is anything outside the folder that is named.
#
# It is not run on `target` unless that is asked for by name: the Kislap its owner runs is
# built there.
param(
    [switch]$Look,
    [string]$TargetDir = 'target-next'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$target = Join-Path $root $TargetDir
if (-not (Test-Path $target)) {
    Write-Host "$target is not there: nothing to free."
    exit 0
}

# How much room a drive has, in GB: what a folder holds is counted twice over where files
# are shared between its folders, so what was freed is read off the drive itself.
function Room() {
    $drive = (Get-Item $target).PSDrive
    return [math]::Round($drive.Free / 1GB, 1)
}

$before = Room
$caches = @(Get-ChildItem $target -Directory -ErrorAction SilentlyContinue | ForEach-Object { Join-Path $_.FullName 'incremental' } | Where-Object { Test-Path $_ })
$stale = @()
foreach ($deps in @(Get-ChildItem $target -Directory | ForEach-Object { Join-Path $_.FullName 'deps' } | Where-Object { Test-Path $_ })) {
    # The programs of the tests are named NAME-HASH.exe: of each name the newest stays.
    $programs = Get-ChildItem $deps -File | Where-Object { $_.Name -match '^(.+)-[0-9a-f]{16}\.(exe|pdb)$' }
    foreach ($group in ($programs | Group-Object { ($_.Name -replace '-[0-9a-f]{16}\.(exe|pdb)$', '') + $_.Extension })) {
        $stale += @($group.Group | Sort-Object LastWriteTime -Descending | Select-Object -Skip 1)
    }
}
$staleSize = [math]::Round((($stale | Measure-Object Length -Sum).Sum) / 1GB, 2)
Write-Host "$($caches.Count) folder(s) the compiler keeps to build faster, and $($stale.Count) old program(s) of the tests ($staleSize GB)."
if ($Look) {
    foreach ($cache in $caches) { Write-Host "  $cache" }
    Write-Host 'Nothing was taken away: run it without -Look to free them.'
    exit 0
}
foreach ($cache in $caches) {
    # rmdir is many times as fast as Remove-Item on some hundred thousand small files.
    cmd /c "rmdir /s /q `"$cache`""
}
foreach ($file in $stale) { Remove-Item $file.FullName -Force -ErrorAction SilentlyContinue }
$after = Room
Write-Host "Freed $([math]::Round($after - $before, 1)) GB: the drive has $after GB of room now."
exit 0
