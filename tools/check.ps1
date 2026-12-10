# The regular check of Kislap: one command that tries everything there is a test for, and
# says at the end what is well and what is not.
#
#   tools\check.ps1              everything (about 55 minutes; it opens windows)
#   tools\check.ps1 -Quick       what needs no window: it builds, and runs the unit tests
#   tools\check.ps1 -Only lessons,windows     only the steps that are named
#
# The steps, in the order they are run:
#
#   units     every unit test of the six crates, and how each screen looks at every size
#   guest     what somebody sees who is not signed in to the Arcade Club: the home page, the
#             page where a member signs in, the locks on what is the club's
#   byhand    the sums of the textbook against the bench: each circuit a student reckons
#             by hand is built from the parts of Kislap, run, and held against its sum
#             (byhand.rs). What was held is counted, and docs\CALCULATIONS.md has to
#             list it as it stands (tools\byhand_ledger.py)
#   lessons   every step of every lesson, played and looked at: nothing cut off, nothing
#             over anything else, every light where it is meant. Then all of them once
#             more, one after another in one application, as somebody watches them: what
#             one lesson leaves behind may not spoil the next
#   presses   everything there is to press, pressed, in every place: nothing breaks, and
#             what a press brings up is looked at as every page is
#   files     the circuits that come with Kislap as files with nonsense in them, sixty
#             of each (the unit tests open four of each): opened, drawn and run, and
#             nothing breaks
#   windows   the application itself, worked with mouse and keyboard as a person works it
#             (tests\e2e): it opens a window for each of its tests
#   browser   a real browser (Edge or Chrome, without a window) opens the page of a board
#             and speaks to it over a WebSocket (tools\browser_check.py)
#   club      the script that goes on the club's sheet answers as it should, tried without
#             Google (tools\club\check.js; left out where there is no Node)
#   build     the Kislap that is handed out is compiled, as one piece (the profile
#             `ship`), and may not leave a warning
#   ship      that Kislap says its version, and is nobody's until somebody signs in: it
#             does not take --member. And a circuit is built in it with mouse and
#             keyboard, and does what it should: what was tried above is the build of
#             the tests, and this is the one that goes out
#   words     the house rules of what is written: no long dash anywhere, in every file
#             that is kept, and the search itself is tried on a file that has one
#   every     no test slipped out: each one cargo lists was seen to pass in a step above,
#             and docs\TESTS.md is the list as it stands (tools\tests_ledger.py). It is
#             run when everything is, and when it is asked for by name
#
# The tests are built with the profile `release`, into target-next\release. Those that
# work the application from outside are built with `club-test`: a Kislap that is signed in
# by `--member`. The one that is handed out is built without, with the profile `ship`,
# into target-next\ship: that is the one to pack, and the scripts that pack refuse the
# other.
#
# Everything is built into target-next, beside the build the owner runs, which is never
# touched. What each step printed is kept in target-next\check, one file for each.
#
# Run it before a commit that changes more than words, and always before a version is
# packed. It ends with 0 when all is well, and with 1 when something is not.
param(
    [switch]$Quick,
    [string[]]$Only = @(),
    [string]$TargetDir = 'target-next'
)
$ErrorActionPreference = 'Continue'
# `-Only lessons,windows` arrives as one word when the script is run with `powershell -File`.
$Only = @($Only | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root
$logs = Join-Path $root "$TargetDir\check"
New-Item -ItemType Directory -Force -Path $logs | Out-Null
# The Kislap that is handed out, and the one the tests are run on.
$program = Join-Path $root "$TargetDir\ship\kislap.exe"
$forTests = Join-Path $root "$TargetDir\release\kislap.exe"
$steps = if ($Only.Count -gt 0) { $Only } elseif ($Quick) { @('units', 'guest', 'byhand', 'club', 'build', 'words') } else { @('units', 'guest', 'byhand', 'lessons', 'presses', 'files', 'windows', 'browser', 'club', 'build', 'ship', 'words', 'every') }
# What an earlier run printed is not what this one found: a full run begins with no logs.
if ($Only.Count -eq 0 -and -not $Quick) { Get-ChildItem $logs -Filter *.txt -ErrorAction SilentlyContinue | Remove-Item -ErrorAction SilentlyContinue }
$results = [System.Collections.Generic.List[object]]::new()
# Whether the Kislap that is handed out was built in this run.
$built = $false

function Note($step, $well, $says, $seconds) {
    $results.Add([pscustomobject]@{ Step = $step; Well = $well; Says = $says; Seconds = [math]::Round($seconds) })
    $mark = if ($well) { 'ok   ' } else { 'WRONG' }
    Write-Host ("{0} {1,-8} {2}  ({3} s)" -f $mark, $step, $says, [math]::Round($seconds))
}

# Runs cargo with what it prints kept in a file, and gives back the lines of that file.
function Cargo($name, $arguments) {
    $log = Join-Path $logs "$name.txt"
    cmd /c "cargo $arguments > `"$log`" 2>&1"
    $script:code = $LASTEXITCODE
    return Get-Content $log -ErrorAction SilentlyContinue
}

# How many tests passed, failed and were left out, from the lines cargo printed.
function Count($lines) {
    $passed = 0; $failed = 0; $ignored = 0
    foreach ($line in $lines) {
        if ($line -match '^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored') {
            $passed += [int]$Matches[1]; $failed += [int]$Matches[2]; $ignored += [int]$Matches[3]
        }
    }
    return @($passed, $failed, $ignored)
}

# What the program says its version is.
function Version() {
    $said = Join-Path $logs 'version.txt'
    Remove-Item $said -ErrorAction SilentlyContinue
    if (Test-Path $program) { Start-Process -FilePath $program -ArgumentList '--version' -RedirectStandardOutput $said -Wait -WindowStyle Hidden }
    return (Get-Content $said -ErrorAction SilentlyContinue | Select-Object -First 1)
}

# The Kislap that is handed out: built without what the tests need, and as one piece.
function Ship() {
    $lines = Cargo 'build' "build --profile ship -p kislap-app --target-dir $TargetDir"
    $script:built = ($script:code -eq 0)
    return $lines
}

foreach ($step in $steps) {
    $began = Get-Date
    switch ($step) {
        'units' {
            $lines = Cargo 'units' "test --release --workspace --target-dir $TargetDir"
            $counts = Count $lines
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -gt 0)
            Note $step $well "$($counts[0]) passed, $($counts[1]) failed" ((Get-Date) - $began).TotalSeconds
        }
        'guest' {
            # Whether somebody is signed in is one thing known to the whole program, and in
            # the tests everybody is: these are run by themselves as somebody who is not.
            $env:KISLAP_GUEST = '1'
            $lines = Cargo 'guest' "test --release -p kislap-app --target-dir $TargetDir --bin kislap -- --nocapture not_signed_in edition:: home::"
            Remove-Item Env:KISLAP_GUEST -ErrorAction SilentlyContinue
            $counts = Count $lines
            $looked = @($lines | Where-Object { $_ -match 'looked at as somebody who is not signed in' }).Count
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -ge 4) -and ($looked -eq 1)
            Note $step $well "$($counts[0]) passed, $($counts[1]) failed$(if ($looked -ne 1) { ': the pages were not looked at' })" ((Get-Date) - $began).TotalSeconds
        }
        'byhand' {
            # The units run these too, and a sum that is not held fails there. Here they
            # are counted: a check that has quietly stopped holding anything is seen, and
            # so is a sum that was added and not written down.
            $lines = Cargo 'byhand' "test --release -p kislap-app --target-dir $TargetDir --bin kislap byhand:: -- --nocapture"
            $counts = Count $lines
            $held = @($lines | Where-Object { $_ -match '^held: ' }).Count
            $not = @($lines | Where-Object { $_ -match '^NOT held: ' }).Count
            $ledger = Join-Path $logs 'byhand-ledger.txt'
            cmd /c "python tools\byhand_ledger.py --check `"$(Join-Path $logs 'byhand.txt')`" > `"$ledger`" 2>&1"
            $listed = ($LASTEXITCODE -eq 0)
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -ge 11) -and ($held -ge 450) -and ($not -eq 0) -and $listed
            $says = "$held sums held against the bench, $not not held"
            if (-not $listed) { $says += ': see byhand-ledger.txt' }
            Note $step $well $says ((Get-Date) - $began).TotalSeconds
        }
        'lessons' {
            $env:KISLAP_LOOKS = 'all'
            $lines = Cargo 'lessons' "test --release -p kislap-app --target-dir $TargetDir --bin kislap nothing_is_cut_off_in_any_lesson -- --ignored --nocapture"
            $counts = Count $lines
            $alone = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -eq 1)
            # And once more in a row, in one application.
            $lines = Cargo 'lessons-row' "test --release -p kislap-app --target-dir $TargetDir --bin kislap no_lesson_is_spoilt_by_the_one_before_it -- --ignored --nocapture"
            Remove-Item Env:KISLAP_LOOKS -ErrorAction SilentlyContinue
            $counts = Count $lines
            $row = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -eq 1)
            $says = if ($alone -and $row) { 'nothing wrong' } elseif ($alone) { 'see lessons-row.txt' } else { 'see lessons.txt' }
            Note $step ($alone -and $row) "every lesson looked at, by itself and in a row: $says" ((Get-Date) - $began).TotalSeconds
        }
        'presses' {
            $env:KISLAP_LOOKS = 'all'
            $lines = Cargo 'presses' "test --release -p kislap-app --target-dir $TargetDir --bin kislap nothing_breaks_when_anything_is_pressed -- --ignored --nocapture"
            Remove-Item Env:KISLAP_LOOKS -ErrorAction SilentlyContinue
            $counts = Count $lines
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -eq 1)
            $said = @($lines | Where-Object { $_ -match 'places, everything in them pressed' } | Select-Object -Last 1)
            Note $step $well "$(if ($well) { $said } else { 'see presses.txt' })" ((Get-Date) - $began).TotalSeconds
        }
        'files' {
            $env:KISLAP_NONSENSE = '60'
            $lines = Cargo 'files' "test --release -p kislap-app --target-dir $TargetDir --bin kislap a_circuit_file_with_nonsense_in_it -- --nocapture"
            Remove-Item Env:KISLAP_NONSENSE -ErrorAction SilentlyContinue
            $counts = Count $lines
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -eq 1)
            $said = @($lines | Where-Object { $_ -match 'files with nonsense in them were opened' } | Select-Object -Last 1)
            Note $step $well "$(if ($well) { $said } else { 'see files.txt' })" ((Get-Date) - $began).TotalSeconds
        }
        'windows' {
            $lines = Cargo 'windows' "test --release -p kislap-app --features club-test --test e2e --target-dir $TargetDir -- --ignored --test-threads=1"
            $counts = Count $lines
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -gt 0)
            Note $step $well "$($counts[0]) passed, $($counts[1]) failed" ((Get-Date) - $began).TotalSeconds
        }
        'browser' {
            # Its circuit is one of the Arcade Club: the Kislap it tries is the one for the tests.
            $null = Cargo 'browser-build' "build --release -p kislap-app --features club-test --target-dir $TargetDir"
            $log = Join-Path $logs 'browser.txt'
            cmd /c "python tools\browser_check.py --program `"$forTests`" > `"$log`" 2>&1"
            $code = $LASTEXITCODE
            $last = (Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 1)
            # 2 is "there is no browser here": that is not a fault of Kislap.
            Note $step ($code -eq 0 -or $code -eq 2) "$last" ((Get-Date) - $began).TotalSeconds
        }
        'club' {
            $log = Join-Path $logs 'club.txt'
            if (Get-Command node -ErrorAction SilentlyContinue) {
                cmd /c "node tools\club\check.js > `"$log`" 2>&1"
                $code = $LASTEXITCODE
                $last = (Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 1)
                Note $step ($code -eq 0) "$last" ((Get-Date) - $began).TotalSeconds
            } else {
                Note $step $true 'there is no Node here: the script of the sheet was not tried' ((Get-Date) - $began).TotalSeconds
            }
        }
        'build' {
            $lines = Ship
            $code = $script:code
            $warnings = @($lines | Where-Object { $_ -match '^warning' -and $_ -notmatch 'generated \d+ warning' }).Count
            $says = Version
            $well = ($code -eq 0) -and ($warnings -eq 0) -and ($says -match '^\d+\.\d+\.\d+$')
            Note $step $well "it says `"$says`", $warnings warning(s)" ((Get-Date) - $began).TotalSeconds
        }
        'ship' {
            # The Kislap that is handed out, told that it is a member's: it is not taken in.
            if (-not $built) { $null = Ship }
            $work = Join-Path $logs 'ship'
            New-Item -ItemType Directory -Force -Path $work | Out-Null
            Remove-Item (Join-Path $work '*.json') -ErrorAction SilentlyContinue
            "wait 1.0`ndump ship.json`nquit`n" | Set-Content -Encoding ascii (Join-Path $work 'ship.script')
            $run = Start-Process -FilePath $program -ArgumentList '--windowed', '--member', '--script', 'ship.script' -WorkingDirectory $work -PassThru
            if (-not $run.WaitForExit(60000)) { $run.Kill() }
            $state = Get-Content (Join-Path $work 'ship.json') -Raw -ErrorAction SilentlyContinue | ConvertFrom-Json
            $says = Version
            $nobodys = ($null -ne $state) -and ($state.club -eq $false) -and ($state.tiles.Count -eq 45) -and ($state.examples.Count -eq 25) -and ($state.version -eq $says)
            # And it works: a circuit built in it with mouse and keyboard lights its LED,
            # with the current that nine volts drive through a thousand ohms and an LED.
            $script = Join-Path $root 'tests\e2e\build_led.script'
            $run = Start-Process -FilePath $program -ArgumentList '--windowed', '--script', "`"$script`"" -WorkingDirectory $work -PassThru
            if (-not $run.WaitForExit(120000)) { $run.Kill() }
            $made = Get-Content (Join-Path $work 'built.json') -Raw -ErrorAction SilentlyContinue | ConvertFrom-Json
            $led = if ($null -ne $made) { @($made.parts | Where-Object { $_.name -eq 'LED1' })[0] } else { $null }
            $amps = if ($null -ne $led) { [double]$led.amps[0] } else { 0.0 }
            $works = ($null -ne $made) -and ($made.parts.Count -eq 4) -and ($made.wires.Count -eq 8) -and ([math]::Abs($amps - 0.0072) -lt 0.0003)
            $says = "version $($state.version), signed in: $($state.club), $($state.tiles.Count) tiles and $($state.examples.Count) circuits open; a circuit built in it carries $([math]::Round($amps * 1000, 2)) mA"
            Note $step ($nobodys -and $works) $says ((Get-Date) - $began).TotalSeconds
        }
        'words' {
            # The long dash is not used in anything that is written here: a comma, a colon
            # or brackets say it. Other people's libraries are as they came, and so are the
            # names the three books give their chapters (docs\books).
            $dash = [string][char]0x2014
            $files = @(git ls-files '*.rs' '*.md' '*.py' '*.ps1' '*.cmd' '*.ino' '*.h' '*.cpp' '*.c' '*.toml' '*.script' '*.gs' '*.js' '*.json' '*.iss' '*.yml' '*.html' '*.wgsl' |
                Where-Object { $_ -notmatch '^assets/esp/libraries/' -and $_ -notmatch '^assets/firmware/.*/(libraries|core)/' -and $_ -notmatch '^docs/books/' -and (Test-Path $_) })
            # A file is searched by its path. Handed the names as words, the search looks
            # at the names and at nothing in the files: so it was until 0.1.11, and this
            # step found nothing in anything, whatever was written.
            $found = @($files | ForEach-Object { Select-String -LiteralPath $_ -SimpleMatch $dash -List -Encoding UTF8 } | ForEach-Object { $_.Path })
            # So the search is tried on a file that has one, every time: a search that
            # does not see it there sees it nowhere.
            $proof = Join-Path $logs 'words-proof.txt'
            [System.IO.File]::WriteAllText($proof, "a line with a long dash $dash in it", (New-Object System.Text.UTF8Encoding($false)))
            $sees = @(Select-String -LiteralPath $proof -SimpleMatch $dash -List -Encoding UTF8).Count -eq 1
            $found | Set-Content (Join-Path $logs 'words.txt')
            $well = ($found.Count -eq 0) -and $sees -and ($files.Count -gt 300)
            Note $step $well "$($files.Count) files read, $($found.Count) with a long dash$(if (-not $sees) { ': and the search does not see one where there is one' })" ((Get-Date) - $began).TotalSeconds
        }
        'every' {
            # It is done last of all, below: after the Kislap to hand out is built again.
        }
        default { Note $step $false 'there is no such step' 0 }
    }
}

# No test slipped out: each one there is was seen to pass in a step above. Cargo is asked
# which tests there are, those that work the application from outside too.
if ($steps -contains 'every') {
    $began = Get-Date
    $log = Join-Path $logs 'every.log'
    cmd /c "python tools\tests_ledger.py --check `"$logs`" --target-dir $TargetDir > `"$log`" 2>&1"
    $code = $LASTEXITCODE
    $last = (Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 1)
    Note 'every' ($code -eq 0) "$(if ($code -eq 0) { $last } else { 'see every.log' })" ((Get-Date) - $began).TotalSeconds
}

$wrong = @($results | Where-Object { -not $_.Well })
Write-Host ''
if ($wrong.Count -eq 0) {
    Write-Host "All is well: $($results.Count) step(s). What each printed is in $logs"
    exit 0
}
Write-Host "$($wrong.Count) of $($results.Count) step(s) are not well: $(($wrong | ForEach-Object { $_.Step }) -join ', '). See $logs"
exit 1
