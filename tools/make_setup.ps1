# Makes the installer of Kislap, from tools\setup\kislap.iss, with Inno Setup 6
# (winget install -e --id JRSoftware.InnoSetup --scope user).
#
#   cargo build --release -p kislap-app
#   tools\make_setup.ps1                      gives dist\setup\Kislap-Setup.exe
#   tools\make_setup.ps1 -Program target-next\ship\kislap.exe
#
# There is one Kislap. What of it is for the members of the Arcade Club opens when a member
# signs in (crates\kislap-app\src\edition.rs): the installer is the same for everybody.
#
# The script asks the program itself for its version (kislap.exe --version), and stops when
# the program is one that was built for the tests (--features club-test): that one is
# signed in by an option of its command line, and is not to be handed out.
#
# The installer is not signed. Windows SmartScreen therefore warns the first people who run
# it ("Windows protected your PC"): that warning goes only with a code-signing certificate
# in the name of whoever publishes Kislap, which is bought from a certificate authority or
# got through Microsoft's Trusted Signing. With one, sign the program before this script and
# dist\setup\Kislap-Setup.exe after it:
#   signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /a FILE
# The Kislap of the Microsoft Store (tools\make_msix.py) is signed by the Store, and gets no
# such warning.
param(
    [string]$Program = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$program = if ($Program) { (Resolve-Path $Program).Path } else { Join-Path $root 'target\release\kislap.exe' }
if (-not (Test-Path $program)) { throw "$program is not there: build it first." }
# The program says its version: "0.1.5". It has no console of its own, so what it says is
# read from a file.
$said = Join-Path $env:TEMP 'kislap-version.txt'
Remove-Item $said -ErrorAction SilentlyContinue
Start-Process -FilePath $program -ArgumentList '--version' -RedirectStandardOutput $said -Wait -WindowStyle Hidden
$is = (Get-Content $said -ErrorAction SilentlyContinue | Select-Object -First 1)
if (-not $is) { throw "$program did not say its version. Build it again." }
$version = $is.Trim()
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "$program says `"$version`": it is not a Kislap to hand out. Build it without --features club-test." }
$output = 'Kislap-Setup'
$compiler = @(
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
    'C:\Program Files\Inno Setup 6\ISCC.exe'
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $compiler) { throw 'Inno Setup 6 is not installed: winget install -e --id JRSoftware.InnoSetup --scope user' }
New-Item -ItemType Directory -Force -Path (Join-Path $root 'dist\setup') | Out-Null
& $compiler /Qp "/DAppVersion=$version" "/DProgram=$program" "/DOutputName=$output" (Join-Path $root 'tools\setup\kislap.iss')
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed ($LASTEXITCODE)." }
$setup = Join-Path $root "dist\setup\$output.exe"
$size = [math]::Round((Get-Item $setup).Length / 1MB, 1)
Write-Host "$setup  ($size MB)"
