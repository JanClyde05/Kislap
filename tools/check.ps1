# The regular check of Kislap: one command that tries everything there is a test for, and
# says at the end what is well and what is not.
#
#   tools\check.ps1              everything (about an hour and a half; its windows are
#                                made off the edge of the screen, out of the way)
#   tools\check.ps1 -Quick       what needs no window: it builds, and runs the unit tests
#   tools\check.ps1 -Only lessons,windows     only the steps that are named
#
# The steps, in the order they are run:
#
#   units     every unit test of the six crates, and how each screen looks at every size.
#             They are run two to a processor: each has a busy computer, and one that
#             counts on a quiet one fails here
#   laws      the laws no circuit can break (laws.rs): every bench the unit tests set up
#             keeps its books (at every node, at the legs of every part, in its power,
#             and at the node inside an amplifier), and a circuit whose books are out
#             fails its test. Here
#             the books are counted, and how near the worst came to each limit is
#             said (tools\laws_ledger.py)
#   second    a second opinion: every circuit the unit tests ran is written down the way
#             SPICE reads one, and ngspice, a program other people wrote, is asked about
#             each (tools\second_opinion.py). A circuit at rest is asked twice: held where
#             Kislap has it, what ngspice's own equations lack at each wire, and left to
#             itself, where ngspice comes to rest. One that still moves is run there from
#             nothing. The check is tried itself: a wire is moved and has to be found.
#             Fewer than 2000 circuits held is a failure too: a check that has quietly
#             stopped holding circuits looks like one that finds nothing.
#             ngspice is no part of Kislap; left out where it is not on the computer
#   guest     what somebody sees who is not signed in to the Arcade Club: the home page, the
#             page where a member signs in, the locks on what is the club's
#   byhand    the sums of the textbook against the bench: each circuit a student reckons
#             by hand is built from the parts of Kislap, run, and held against its sum
#             (byhand.rs). What was held is counted, and docs\CALCULATIONS.md has to
#             list it as it stands (tools\byhand_ledger.py)
#   figures   what every circuit that comes with Kislap gives, wire by wire, to its fourth
#             place (gives.rs), held against docs\FIGURES.md, the page of the version
#             before: a figure that moved is a model that was changed, and is written
#             down with its reason (tools\figures-moved.txt), or it is a fault nobody
#             meant (tools\figures_ledger.py)
#   speed     how fast the chip of a board is: the programs that come with Kislap have to
#             run on it faster than on a real one. It is asked here, by itself, and is no
#             unit test: on a computer that is given to other things the answer is about
#             the computer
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
#             (tests\e2e): it opens a window for each of its tests, off the edge of the
#             screen and not in front (--aside), so that nobody at the computer is in
#             its way
#   browser   a real browser (Edge or Chrome, without a window) opens the page of a board
#             and speaks to it over a WebSocket (tools\browser_check.py)
#   club      the script that goes on the club's sheet answers as it should, tried without
#             Google (tools\club\check.js; left out where there is no Node)
#   debug     the unit tests of the solver and of the chips once more, built as a
#             debug build is: a sum that overflows, and whatever the code asserts of
#             itself, stops there, and passes unseen in a release
#   style     what clippy remarks on: no more remarks than were counted when the
#             count was last written down (tools\clippy-baseline.txt)
#   docs      what is written about Kislap agrees with Kislap: the version in every
#             place that says it, every link and picture there, the listing of the
#             Store within its lengths (tools\docs_check.py)
#   voice     every recording says the words of its step: a recogniser wrote each one
#             down once (tools\check_voice.py), what it heard is kept beside the
#             recordings, and here that is held against the words: the two have to be
#             alike, and every figure of the step has to be among what was heard. A
#             recording that was never heard, or was changed since, fails. The reading
#             is tried too, on figures it has to ring for and on figures said in words
#   deps      no crate Kislap is built from has a known hole: Cargo.lock against the
#             list of RustSec (cargo audit; left out where there is no cargo-audit,
#             or where the list cannot be fetched)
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
$steps = if ($Only.Count -gt 0) { $Only } elseif ($Quick) { @('units', 'laws', 'guest', 'byhand', 'figures', 'club', 'docs', 'voice', 'build', 'words') } else { @('units', 'laws', 'second', 'guest', 'byhand', 'figures', 'speed', 'lessons', 'presses', 'files', 'windows', 'browser', 'club', 'debug', 'style', 'docs', 'voice', 'deps', 'build', 'ship', 'words', 'every') }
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
            # Every bench a test sets up writes what its books say: `laws` counts them.
            $books = Join-Path $logs 'books.tsv'
            # What the run before this one wrote is kept, and `laws` holds the two against
            # each other test by test: the same tests take the same steps (LEARNED 185).
            $kept = Join-Path $logs 'books-of-units.tsv'
            if (Test-Path $kept) { Move-Item $kept (Join-Path $logs 'books-before.tsv') -Force }
            Remove-Item $books -ErrorAction SilentlyContinue
            $env:KISLAP_BOOKS = $books
            # And every bench that is let go of is written down the way SPICE reads a
            # circuit: `second` asks ngspice about each.
            $second = Join-Path $logs 'second'
            Remove-Item $second -Recurse -Force -ErrorAction SilentlyContinue
            $env:KISLAP_SECOND = $second
            # Every crate is run to its end: a test that fails in one must not hide the tests
            # of the crates after it. And the tests are run two to a processor, so that each
            # has a busy computer: one that counts on a quiet one fails here, and not on
            # the day somebody works at the computer while the check runs (LEARNED 158).
            $crowd = 2 * [Environment]::ProcessorCount
            $lines = Cargo 'units' "test --release --workspace --no-fail-fast --target-dir $TargetDir -- --test-threads=$crowd"
            Remove-Item Env:KISLAP_BOOKS -ErrorAction SilentlyContinue
            Remove-Item Env:KISLAP_SECOND -ErrorAction SilentlyContinue
            if (Test-Path $books) { Copy-Item $books $kept -Force }
            $counts = Count $lines
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -gt 0)
            Note $step $well "$($counts[0]) passed, $($counts[1]) failed" ((Get-Date) - $began).TotalSeconds
        }
        'second' {
            # What ngspice makes of every circuit the unit tests ran and wrote down. It is
            # no part of Kislap: where it is not on the computer that is said, and nothing
            # is held against it.
            $second = Join-Path $logs 'second'
            if ($steps -notcontains 'units') {
                # Asked for by itself: the tests that write their circuits down are run for it.
                Remove-Item $second -Recurse -Force -ErrorAction SilentlyContinue
                $env:KISLAP_SECOND = $second
                $null = Cargo 'second-tests' "test --release -p kislap-sim -p kislap-app --no-fail-fast --target-dir $TargetDir"
                Remove-Item Env:KISLAP_SECOND -ErrorAction SilentlyContinue
            }
            $said = Join-Path $logs 'second.txt'
            cmd /c "python tools\second_opinion.py `"$second`" --least 2000 > `"$said`" 2>&1"
            $code = $LASTEXITCODE
            $last = (Get-Content $said -ErrorAction SilentlyContinue | Select-Object -Last 1)
            if ($code -eq 3) {
                Note $step $true 'ngspice is not on this computer: no second opinion was asked for' ((Get-Date) - $began).TotalSeconds
            } else {
                Note $step ($code -eq 0) "$last$(if ($code -ne 0) { ': see second.txt' })" ((Get-Date) - $began).TotalSeconds
            }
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
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -ge 11) -and ($held -ge 500) -and ($not -eq 0) -and $listed
            $says = "$held sums held against the bench, $not not held"
            if (-not $listed) { $says += ': see byhand-ledger.txt' }
            Note $step $well $says ((Get-Date) - $began).TotalSeconds
        }
        'figures' {
            # What every circuit that comes with Kislap gives, held against the page of
            # the version before. The units run the test too; here what it printed is
            # held against the page, and a figure that moved without a reason is a fault.
            $lines = Cargo 'figures' "test --release -p kislap-app --target-dir $TargetDir --bin kislap gives:: -- --nocapture"
            $counts = Count $lines
            $said = Join-Path $logs 'figures-ledger.txt'
            cmd /c "python tools\figures_ledger.py --check `"$(Join-Path $logs 'figures.txt')`" > `"$said`" 2>&1"
            $listed = ($LASTEXITCODE -eq 0)
            $last = (Get-Content $said -ErrorAction SilentlyContinue | Select-Object -Last 1)
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -ge 2) -and $listed
            Note $step $well "$(if ($listed) { $last } else { 'the page is not what Kislap gives: see figures-ledger.txt' })" ((Get-Date) - $began).TotalSeconds
        }
        'speed' {
            # One test, by itself: nothing else of the check runs meanwhile, and what it
            # says is the least the chip did of the programs it was given.
            $lines = Cargo 'speed' "test --release -p kislap-avr --test firmware --target-dir $TargetDir -- --ignored --test-threads=1 --nocapture"
            $counts = Count $lines
            $times = @($lines | ForEach-Object { if ($_ -match ', ([\d.]+) times real time; by the clock') { [double]$Matches[1] } })
            $least = if ($times.Count -gt 0) { ($times | Measure-Object -Minimum).Minimum } else { 0 }
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -ge 1) -and ($times.Count -ge 3)
            Note $step $well "the chip of a board runs its programs at $least times the speed of a real one at the least" ((Get-Date) - $began).TotalSeconds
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
        'laws' {
            $books = Join-Path $logs 'books.tsv'
            if ($steps -notcontains 'units') {
                # Asked for by itself: the tests that set up a bench are run for it.
                Remove-Item $books -ErrorAction SilentlyContinue
                $env:KISLAP_BOOKS = $books
                $lines = Cargo 'laws' "test --release -p kislap-app --target-dir $TargetDir --bin kislap -- byhand:: examples:: units:: supply:: esplive:: laws::"
                Remove-Item Env:KISLAP_BOOKS -ErrorAction SilentlyContinue
            }
            $said = Join-Path $logs 'laws-ledger.txt'
            $before = Join-Path $logs 'books-before.tsv'
            $against = if (($steps -contains 'units') -and (Test-Path $before)) { " --before `"$before`"" } else { '' }
            cmd /c "python tools\laws_ledger.py --check `"$books`"$against > `"$said`" 2>&1"
            $code = $LASTEXITCODE
            $last = (Get-Content $said -ErrorAction SilentlyContinue | Select-Object -Last 1)
            Note $step ($code -eq 0) "$last" ((Get-Date) - $began).TotalSeconds
        }
        'debug' {
            # No `--release`: sums are checked for overflow, and what the code asserts
            # of itself is asserted.
            $lines = Cargo 'debug' "test -p kislap-sim -p kislap-avr -p kislap-pic -p kislap-esp --target-dir $TargetDir"
            $counts = Count $lines
            $well = ($script:code -eq 0) -and ($counts[1] -eq 0) -and ($counts[0] -ge 150)
            Note $step $well "$($counts[0]) passed, $($counts[1]) failed, built as a debug build is" ((Get-Date) - $began).TotalSeconds
        }
        'style' {
            $lines = Cargo 'style' "clippy --workspace --all-targets --target-dir $TargetDir --message-format short"
            $remarks = @($lines | Where-Object { $_ -match ': warning: ' }).Count
            $most = [int](Get-Content 'tools\clippy-baseline.txt' | Where-Object { $_ -match '^\d+$' } | Select-Object -First 1)
            $well = ($script:code -eq 0) -and ($remarks -le $most)
            Note $step $well "clippy has $remarks remarks, and $most is the most there may be" ((Get-Date) - $began).TotalSeconds
        }
        'docs' {
            $log = Join-Path $logs 'docs.txt'
            cmd /c "python tools\docs_check.py > `"$log`" 2>&1"
            $code = $LASTEXITCODE
            $last = (Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 1)
            # And the search itself: a page that points at nothing has to be seen.
            cmd /c "python tools\docs_check.py --try >> `"$log`" 2>&1"
            $sees = ($LASTEXITCODE -eq 0)
            # Two things that are written from others: the sheet for a real bench, from the
            # page of sums, and the cells worked a second time, held to their handbook.
            cmd /c "python tools\bench_sheet.py --check >> `"$log`" 2>&1"
            $sheet = ($LASTEXITCODE -eq 0)
            cmd /c "python tools\cells_second.py --check >> `"$log`" 2>&1"
            $cells = ($LASTEXITCODE -eq 0)
            $more = "$(if (-not $sees) { ': and the search does not see a link that points at nothing' })$(if (-not $sheet) { ': and the sheet for a bench is not what the page of sums gives' })$(if (-not $cells) { ': and the cells worked a second time are not held' })"
            Note $step (($code -eq 0) -and $sees -and $sheet -and $cells) "$last$more" ((Get-Date) - $began).TotalSeconds
        }
        'voice' {
            # Nothing listens here. Every recording was written down by a recogniser when
            # it was made, and what was heard is kept with the recordings: that is held
            # against the words of each step, and a recording that was changed since it
            # was heard, or never heard at all, is said.
            $log = Join-Path $logs 'voice.txt'
            cmd /c "python tools\check_voice.py --check > `"$log`" 2>&1"
            $code = $LASTEXITCODE
            $last = (Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 1)
            # And the reading itself: a figure that was heard as another has to be seen,
            # and a figure said in three words must not be taken for three figures.
            cmd /c "python tools\check_voice.py --try >> `"$log`" 2>&1"
            $reads = ($LASTEXITCODE -eq 0)
            Note $step (($code -eq 0) -and $reads) "$last$(if (-not $reads) { ': and the reading of what was heard does not read as it should' })" ((Get-Date) - $began).TotalSeconds
        }

        'deps' {
            $log = Join-Path $logs 'deps.txt'
            $audit = Join-Path $root "$TargetDir\tools\bin\cargo-audit.exe"
            if (-not (Test-Path $audit)) {
                $found = Get-Command cargo-audit -ErrorAction SilentlyContinue
                $audit = if ($found) { $found.Source } else { '' }
            }
            if ($audit) {
                cmd /c "`"$audit`" audit --db `"$(Join-Path $root "$TargetDir\advisory-db")`" > `"$log`" 2>&1"
                # What it said is held against the list of what was looked at: a hole, a crate
                # nobody looks after any more, or a version taken back that is not on that
                # list is wrong, and so is a line of the list that is found no more.
                $said = Join-Path $logs 'deps-held.txt'
                cmd /c "python tools\deps_check.py `"$log`" > `"$said`" 2>&1"
                $code = $LASTEXITCODE
                $last = (Get-Content $said -ErrorAction SilentlyContinue | Select-Object -Last 1)
                cmd /c "python tools\deps_check.py --try >> `"$said`" 2>&1"
                $sees = ($LASTEXITCODE -eq 0)
                Note $step (($code -eq 0) -and $sees) "$last$(if (-not $sees) { ': and the search does not see a hole' })" ((Get-Date) - $began).TotalSeconds
            } else {
                Note $step $true 'there is no cargo-audit here: the crates were not held against the list of RustSec' ((Get-Date) - $began).TotalSeconds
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
            $run = Start-Process -FilePath $program -ArgumentList '--windowed', '--aside', '--member', '--script', 'ship.script' -WorkingDirectory $work -PassThru
            if (-not $run.WaitForExit(60000)) { $run.Kill() }
            $state = Get-Content (Join-Path $work 'ship.json') -Raw -ErrorAction SilentlyContinue | ConvertFrom-Json
            $says = Version
            # What nobody has to sign in for: the 45 tiles and the 25 circuits of the first
            # Kislap, and two circuits of 0.1.17 that are made of nothing but those parts.
            $nobodys = ($null -ne $state) -and ($state.club -eq $false) -and ($state.tiles.Count -eq 45) -and ($state.examples.Count -eq 27) -and ($state.version -eq $says)
            # And it works: a circuit built in it with mouse and keyboard lights its LED,
            # with the current that nine volts drive through a thousand ohms and an LED.
            $script = Join-Path $root 'tests\e2e\build_led.script'
            $run = Start-Process -FilePath $program -ArgumentList '--windowed', '--aside', '--script', "`"$script`"" -WorkingDirectory $work -PassThru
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
