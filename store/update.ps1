# Makes everything an update of Kislap in the Microsoft Store needs, for the version that
# stands in Cargo.toml:
#
#   store\update.ps1            builds the Kislap that is handed out, packs it, makes the page
#   store\update.ps1 -Open      and opens the page and the folder when it is done
#   store\update.ps1 -NoBuild   packs the program that is already built
#
# What it leaves:
#
#   store\upload\Kislap-1.1.14.0.msix   the package to give to Partner Center (for Kislap 0.1.14)
#   store\upload\update.html            the four steps, each text and path behind a Copy button
#   dist\try\kislap.exe                 the same program by itself, to try before it is sent
#
# A package of an earlier version that lay in store\upload is moved to dist\old, and so is
# the program that was in dist\try: what is in those two folders is the newest, and nothing
# else. store\update.cmd is this with -Open, for a double click.
#
# It does not run the check. For a version that is to go out, run tools\check.ps1 first: it
# takes three quarters of an hour and tries everything there is a test for.
param(
    [switch]$Open,
    [switch]$NoBuild,
    [string]$TargetDir = 'target-next'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root

function Halt($words) {
    Write-Host ''
    Write-Host "STOPPED: $words" -ForegroundColor Red
    exit 1
}

# What a program says its version is. It has no console, so it writes to a file.
function Says($program) {
    $said = Join-Path $env:TEMP 'kislap-version.txt'
    Remove-Item $said -ErrorAction SilentlyContinue
    Start-Process -FilePath $program -ArgumentList '--version' -RedirectStandardOutput $said -Wait -WindowStyle Hidden
    $line = (Get-Content $said -ErrorAction SilentlyContinue | Select-Object -First 1)
    if ($line) { return $line.Trim() }
    return ''
}

# The version is the one the application is built with.
$found = Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"'
if (-not $found) { Halt 'Cargo.toml does not say the version of Kislap.' }
$numbers = $found.Matches[0].Groups
$version = "$($numbers[1].Value).$($numbers[2].Value).$($numbers[3].Value)"
$packed = "$([int]$numbers[1].Value + 1).$($numbers[2].Value).$($numbers[3].Value).0"
Write-Host "Kislap $version, which the Store knows as the package $packed"

# The words that say what is new have to be this version's, before anything is built.
$listing = Get-Content (Join-Path $root 'store\LISTING.md') -Raw -Encoding UTF8
if ($listing -notmatch "(?s)\*\*What's new in this version\*\*\s*``````\s*Version $([regex]::Escape($version))\.") {
    Halt "store\LISTING.md still says what was new in another version. Write the text for $version under `"What's new in this version`", beginning with `"Version $version.`""
}

$program = Join-Path $root "$TargetDir\ship\kislap.exe"
if (-not $NoBuild) {
    Write-Host ''
    Write-Host '1 of 4  Building the Kislap that is handed out (some minutes the first time)...'
    cargo build --profile ship -p kislap-app --target-dir $TargetDir
    if ($LASTEXITCODE -ne 0) { Halt 'It did not build. What cargo said is above.' }
}
if (-not (Test-Path $program)) { Halt "$program is not there: run this without -NoBuild." }
$says = Says $program
if ($says -ne $version) { Halt "$program says `"$says`", and Cargo.toml says $version. Run this without -NoBuild." }

Write-Host ''
Write-Host '2 of 4  Packing it for the Store...'
python tools\make_msix.py --program $program
if ($LASTEXITCODE -ne 0) { Halt 'The package was not made. What the packer said is above.' }

Write-Host ''
Write-Host '3 of 4  Making the page of the four steps...'
python tools\make_store_page.py
if ($LASTEXITCODE -ne 0) { Halt 'The page was not made. What was said is above.' }

Write-Host ''
Write-Host '4 of 4  Putting the same program where it can be tried...'
$trying = Join-Path $root 'dist\try'
$old = Join-Path $root 'dist\old'
New-Item -ItemType Directory -Force -Path $trying, $old | Out-Null
$tried = Join-Path $trying 'kislap.exe'
try {
    if (Test-Path $tried) {
        $was = Says $tried
        if ($was -and $was -ne $version) { Move-Item $tried (Join-Path $old "kislap-$was.exe") -Force }
    }
    Copy-Item $program $tried -Force
    Write-Host "$tried"
} catch {
    # It is open: somebody is trying the one before. The new one goes beside it.
    $tried = Join-Path $trying "kislap-$version.exe"
    Copy-Item $program $tried -Force
    Write-Host "dist\try\kislap.exe is in use, so the new one is $tried"
}

$package = Join-Path $root "store\upload\Kislap-$packed.msix"
$page = Join-Path $root 'store\upload\update.html'
Write-Host ''
Write-Host 'Done.' -ForegroundColor Green
Write-Host "  The package:  $package"
Write-Host "  The steps:    $page"
Write-Host "  To try first: $tried"
Write-Host ''
Write-Host 'Next: open the page of the steps and do the four of them. store\README.md says the same in words.'
if ($Open) {
    Start-Process $page
    Start-Process explorer.exe (Join-Path $root 'store\upload')
}
exit 0
