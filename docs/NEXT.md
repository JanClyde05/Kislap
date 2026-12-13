# What is asked now, and how it will be done

Written on 2026-12-06, at the owner's word: "carefully plan out and document first, so you
cannot lose track, and finish what is told afterwards". This is the list to work from. Tick a
line when it is done **and seen**; write under it what was found. `CONTEXT.md`, section 0, has
what was finished before this list (the working notes, kept beside the project).

## Where things stand

**On 13 December 2026** the installer and the website are of 0.1.20, at his word ("you can
now update the website"). Kislap is in the Microsoft Store
(<https://apps.microsoft.com/detail/9N120L3790ZJ>), where it is 0.1.9 until an update has
been sent in and looked at. The installer of 0.1.20 is a release on GitHub
(<https://github.com/JanClyde05/Kislap/releases/tag/v0.1.20>, made by
`tools/publish_installer.py`), because Netlify counts every megabyte the website sends
(`docs/RESEARCH.md`, 4.1). Before it went up it was installed into a folder of its own,
compared with the program it was made from, and removed again. The website
(<https://kislap-circuit-lab.netlify.app>) gives the two ways to get Kislap side by side,
says what the members of the Arcade Club get, and shows Kisla as she moves; its pictures
were taken again from 0.1.20, and its film is the trailer. The paragraph below was written
the day before, and what it says of "nothing sent anywhere" is of that day.

**On 12 December 2026** Kislap is 0.1.20: one program for everybody, which opens on a home
page, with a sign-in for the members of the Arcade Club. It is on GitHub
(<https://github.com/JanClyde05/Kislap>). Version 0.1.9 was sent to the Microsoft Store
at noon of 9 December and waits for its certification; 0.1.20 is packed to follow it as an
update, and the folder `store` is how (`store/README.md`). Nothing of 0.1.17, 0.1.18,
0.1.19 or 0.1.20 was sent anywhere: by his word no update goes out until the open part is
resolved, and the section below says what of it is and what is not. The sixteen sections
after this one say what was asked and what was done: first 0.1.20 (the open list of 0.1.19
taken line by line: op-amps, regulators and timers that drift as they warm, a PIC that
makes a bus pin by pin, the clap held against two papers; and a second opinion on every
circuit from a simulator other people wrote, what every circuit of the menu gives held
from one version to the next, and the changes no test noticed read one by one, which
found a rule of the oscilloscope that did nothing), then 0.1.19 (the open lists of 0.1.18
and 0.1.17
taken line by line: cells that rest and feel the cold, parts that drift as they warm,
radios anywhere on the ground with the curve of the earth, a bus made pin by pin, what a
part stands counted on the clock of the circuit; and checks where nobody worked the answer
out, which found three more faults in the solver and two figures that had moved unseen;
and a check run on a busy computer, which found a name that blinked on the scope and a
click that landed beside its aim),
then 0.1.18 (the first line of what 0.1.17 left open:
cells and batteries that run down; and tests that give a circuit its own time, after three
of them failed on a busy computer), then 0.1.17 (the open list of 0.1.16 taken line by line:
sums held with parts as they are bought, three more chips that say they are fed the
wrong way round, the last 27 lessons with twelve circuits and a microphone, the voice
written down recording by recording; and checks that check the checks: the books of
every circuit, circuits that nobody drew, an audit of the tests by changes to the
solver, which between them found three faults in the solver), then 0.1.16 (nineteen lessons, fifteen of which
design a thing from the need to the circuit measured; eight things more to design; a lock
on the lessons of the club; his comparison with another simulator answered; and a check
that holds 483 sums of the textbook against the bench: the last part of "the still not
done section", and what is left of it), then 0.1.15 (a wire by its name, the four-wire
bus on both families of chips, the nRF24L01+ and LoRa with an air between them, and two
things to design that end in those circuits; it is the third part of "the still not done
section", and says what follows), then 0.1.14 (what feeds a board and what
happens when that gives way, a brushless motor with the controller it needs, and two
things to design that end in those circuits; the second part of it), then 0.1.13 (relays
and MOSFETs on their
boards, the ULN2003A, a stepper, and three things to design that end in a circuit; the
first part of it), then 0.1.12 (a
circuit that is not saved kept against a fault, a start that died told to the next one,
the chip of a board a third faster), then 0.1.11 (a scan for faults, what Kislap
takes of a computer, the folders sorted and a place for the Store), then 0.1.10 (what keeps
up: the solver and the chip of a board, the third pass through the long list), then 0.1.9
(what drives a motor both ways, and servos), then 0.1.8 (motors, the cursors of the
oscilloscope, the frequency response: the first pass, which he asked to have finished
before anything is sent in), then 0.1.7 (the name of a member, a home page that is alive,
copy and paste, and what of this list a first release needs), then 0.1.6 (a whole test,
more lessons, and what was learnt), then 0.1.5.
The program he runs (`target/release/kislap.exe`) is still 0.1.0; the one to try is
`dist/try/kislap.exe`. The installer and the website are of 0.1.20 since 13 December 2026.
`CONTEXT.md` is the working notes: it is kept beside the project and is not on GitHub.

**Where things were moved to in 0.1.11.** The sections below were written as the work was
done and name the files as they were then. `docs/STORE.md` is now `store/LISTING.md`, and
how an update is sent is `store/README.md`; the pictures of the listing went from
`docs/pictures/store` to `store/pictures`; the package for the Store is made into
`store/upload` and no longer into `dist`; the installer is `dist/setup/Kislap-Setup.exe`;
and what is handed out is built with the profile `ship` into `target-next/ship`, where it
was `target-next/release`. `tools/README.md` says what every tool is for.

Everything on the list of 6 December is done (2026-12-07). The program in `target/release/kislap.exe`, the
installer in `dist/Kislap-Setup.exe` and the website (https://kislap-circuit-lab.netlify.app,
Netlify project `a145632d-6b7e-4eef-a238-736091f1cb3b`) were all made from the same code, in
that order. What changes the program after this needs the three of them again:
`cargo build --release -p kislap-app`, `tools/make_setup.ps1`, `tools/make_site.ps1`, and
`npx --yes netlify-cli deploy --prod --dir site --site a145632d-6b7e-4eef-a238-736091f1cb3b`.
Words of a lesson that change need `tools/make_voice.py` before the build; the film of the
whole application needs `tools/make_showcase.py` after it (and `tools/make_site_pictures.py
--film` for the copy of it on the website).

What is not done, and was said so to the owner: the films of the single lessons in `videos/`
are from an earlier pass (33 of 114, with the lessons as they were then); the installer is
not signed; ESP32 firmware, PICs that run from their own RC oscillator and his
`stepperKeyLCD.c` do not run yet; the applications use 82 of the 683 sections of the three
books.

## Version 0.1.20: what a desk can resolve of the open part, and a second opinion (the fourteenth message, going on)

His word of 11 December stands: "resolve the still open part. until then, we will not
release a new update. also please improve your verification checking, add things there too,
that something we might miss, so take a research on that one". 0.1.19 took the open lists
of 0.1.18 and 0.1.17. This takes the list 0.1.19 left, line by line, says of each what
became of it, and then what the checking gained and what it found. Of its fourteen lines
three are done, six are done in part, and five stand as they stood: a bench, an ear and
his word are wanted for three of those, and two were not reached. **Nothing was
released**: 0.1.20 is on GitHub and is packed, and that is all.

### The open list of 0.1.19, line by line

- **"No real part on a real bench."** It stands, and nothing done at a desk takes it away:
  `docs/BENCH.md` is the sheet, fourteen circuits with what Kislap shows and room for what
  a meter shows, and it waits for somebody with the parts. What a desk can add is an
  opinion that is not Kislap's own, and that was added: ngspice, a simulator other people
  wrote, solves every circuit the tests ran that it has the parts for, and the two agree
  (below, and `docs/RESEARCH.md`, 22.1). That is another program, not a bench.
- **"The voice was read, not heard."** It stands. Nothing here can hear. No step of a
  lesson was added or changed, so the recordings are the 1780 that were read for 0.1.19.
- **"Only an alkaline cell rests, feels the cold and has the curves of its handbook."** It
  stands, and was not reached: the pass went to the chips, to the bus of a PIC and to the
  checking. A coin, a lithium-ion and a NiMH cell give what the drain takes at any
  temperature, as before.
- **"An op-amp, a regulator, a 555, the chip of a board and the modules do not drift with
  heat, and one figure stands for a kind where real pieces spread."** Done for the first
  three, and for the regulator of a board. With "Parts drift as they warm" switched on,
  twelve kinds of op-amp move what stands between their inputs by the microvolts for a
  kelvin of their sheets, twelve kinds of regulator move their output by the slope or the
  share their sheets state, and a 555 is slower warm by the two figures of its sheet, one
  for a pulse and one for a part that runs by itself (`docs/RESEARCH.md`, 23, has every
  part and where its figure stands). A 7805 gives 66 mV less in a room at 85 °C than at
  25 °C. An LM358 that makes a hundred and one of what stands between its inputs shows
  42.4 mV more. An NE555 that runs at 481 Hz runs at 475 Hz. The regulator of an Arduino
  moves the same: fed with 9 V in a room at 85 °C, its rail is 5.5 mV lower. A part whose
  sheet states nothing does not move, and the page names every one of them. With the
  switch off, and at 25 °C with it on, every part is what it was, to the last bit. As it
  was: the chip of a board and the modules, and one figure for a kind where pieces spread.
  Tests: `amplifiers_regulators_and_timers_are_what_their_sheets_state_at_25`,
  `an_amplifier_moves_by_what_its_sheet_states_for_a_kelvin`,
  `a_regulator_moves_as_its_sheet_states`,
  `a_555_is_slower_warm_by_what_its_sheet_states_both_ways_of_using_it`,
  `the_regulator_of_a_board_drifts_with_the_room_as_its_sheet_says`, and seven sums more in
  `parts_drift_as_they_warm_by_what_their_sheets_say`: with the four of the two buses of a PIC,
  563 sums in 356 circuits now (`docs/CALCULATIONS.md`).
- **"A PIC has no bus by hand, the four-wire bus by hand has one mode of four, and the
  oscilloscope shows what a sketch drives on the wires, not what the part answers on
  them."** A PIC has both buses by hand now. Its program makes the bus pin by pin, as many
  a program for a PIC does, and the part on those pins answers as it answers a sketch.
  `assets/pic/TwoWire.c` asks a sensor who it is and shows the 104 it says on a port.
  `assets/pic/FourWire.c` sets the channel of an nRF24L01+ to 76 and reads it back, and the
  radio says 2476 MHz. Both come with Kislap as programs to load. The one mode of four is
  what the parts have: the sheet of the nRF24L01+ (8.3) and that of the SX1276 (4.3) each
  state the one way of clocking they take, so a bus made another way is not understood on
  a bench either. The oscilloscope still shows what a program drives, and not what the
  part answers.
  Tests: `a_two_wire_bus_made_pin_by_pin_says_what_its_program_sends`,
  `a_four_wire_bus_made_pin_by_pin_says_what_its_program_sends`,
  `a_pic_asks_a_sensor_who_it_is_over_a_bus_it_makes_pin_by_pin`,
  `a_pic_sets_the_channel_of_a_radio_and_asks_it_back_over_a_bus_it_makes_pin_by_pin`.
- **"The earth is smooth and of one kind."** It stands, and was not reached.
- **"The clap is a figure that is taken, and the microphone adds no noise of its own."**
  The figure is no longer only taken. Two papers measured claps from 60 cm: between 76 dB
  and 85 dB on the average, by the way the hands are held, and 97 dB at the loudest.
  Kislap's 110 dB for 20 ms is what a fast meter would read as 101.7 dB, which is their
  loudest clap from 35 cm: a clap beside a microphone, as the lessons say it is
  (`docs/RESEARCH.md`, 24). Neither paper says how fast its meter was, so that is held with
  an "if" (`docs/LEARNED.md`, 170). The figure was left as it is. Its length is held
  against nothing, and the microphone still adds no noise.
- **"Seven eighths of the solver were never tried by changes."** Two sixteenths more were
  drawn, which makes a quarter: 422 changes, of which 309 were noticed at the first run,
  28 were not, 83 ran out of time and two did not build. The 28 were read one by one, and
  what of them changes an answer is held by tests now (`docs/RESEARCH.md`, 22.3). The 83
  were the find: nearly all of them had waited for one test (below). Three quarters of the
  places were never tried by a drawn sample.
- **"Only the border of a sine has two sides."** Every name a signal can have has two
  sides to its border now, five borders in all: once a signal has a name, it keeps it
  until it is clearly something else. Test: `a_signal_on_any_border_keeps_the_name_it_had`.
- **"What was written last was not tried by changes."** The naming of a signal, with its
  borders, was: 254 changes, of which 212 were noticed at
  the first run and 38 were not. Read one by one, 22 of the 38 are held by tests now, eight
  are equal cases, five stand on a border that only a figure made up bit by bit can stand
  on, and three were the three changes of a rule that was wrong: it called levels that
  creep a sawtooth, and is replaced (below). The aim of a click was not. It is in the application, where one
  change costs a run of all its tests, which is ten minutes.
- **"No test is run a hundred times."** The tests of the solver and of the two chips
  were: those of the solver and of the PIC a hundred rounds each without a failure, and those
  of the chip of a board twenty-three rounds, in ten of which one test failed: the one
  that asked the clock on the wall how fast the chip is. It was mended and given a step
  of its own (below), and the crate then ran eighteen rounds more without a failure, which
  is as many as there was time for. The tests of the application were not: one round of them is ten
  minutes.
- **"What a circuit gives where no sum is written down can still move unseen."** No
  longer. `docs/FIGURES.md` has what each of the 68 circuits of the menu gives, wire by
  wire: the least, the mean and the most over a time of its own, 1290 figures on 362
  wires, each to its fourth place. The step `figures` of the regular check holds every run
  to the page of the version before. A figure that moves is written down with its reason
  (`tools/figures-moved.txt`), or it is a fault nobody meant.
  Tests: `every_circuit_that_comes_with_kislap_says_what_it_gives`,
  `a_figure_is_said_to_its_fourth_place_and_to_nothing_below_the_floor`.
- **"A window opened on his screen once."** None did in this pass, as far as can be told
  from here. The tools that start other programs (the soak, the second opinion, the three
  ledgers) start them without a window of their own now.
- **"Two circuits more are open to everybody, G8 waits for his answer, and the installer
  and the website are still 0.1.0."** All three wait for his word, and two things more
  do: whether ngspice may stay on his computer as a tool of the check (it lies in
  `target-next/tools/ngspice`, is no part of Kislap and is not on GitHub), and whether the
  part of the Rust tools that says which lines the tests run may be put there.

### What the checking gained

- **A second opinion** (`tools/second_opinion.py`, the step `second` of the regular check).
  Every bench a test of the application lets go of is written down the way SPICE reads a
  circuit (`crates/kislap-sim/src/spice.rs`), and ngspice, a program other people wrote, is
  asked about it. A circuit at rest is asked twice: held where Kislap has it, what
  ngspice's own equations lack at each wire, and left to itself, where ngspice comes to
  rest. A circuit that still moved is run there from nothing, twice, and where those two
  runs agree Kislap has to stand where they stand. Of 3127 circuits, 2353 at rest and 50 in
  time could be held, and all 2403 agree: held where Kislap has them, ngspice lacks 0.29
  millionths of the largest current at a wire at the most, and left to itself it comes to
  rest 27 µV from Kislap at the most. 575 have a part SPICE has no word for (an op-amp, a
  regulator, an optocoupler: the three models that are Kislap's alone), and 149 could not
  be held, each with its reason. Before the two agreed, four things had to be made alike,
  each of which had shown as a difference and none of which is a fault of either program
  (`docs/RESEARCH.md`, 22.1). The check is tried itself: in every tenth circuit a wire is
  moved by a millivolt and a thousandth, and has to be found. And it has a floor: the step
  asks for 2000 circuits that could be held (`--least`), so that it cannot pass on a
  handful (`docs/LEARNED.md`, 173).
- **The figures of the circuits that come with Kislap, held** (`tools/figures_ledger.py`,
  the step `figures`). The sums say that a figure is right. This says that a figure is what
  it was, for the 1290 figures nobody wrote a sum for.
- **A patience for every simulator of a test.** The tool that changes the solver has three
  answers, and the third, "ran out of time", had been counted for two passes without
  anybody asking which test was being waited for. Its logs name it: one test, in 168 of
  them. It gives the solver ten million steps, and a change that breaks a model makes its
  circuit crawl through all of them. A simulator of a test stops now after 500 000 steps,
  500 000 solvings or 1000 steps left unsettled, and says what it was asked for; no test
  of the crate needs a fifteenth of that (`docs/RESEARCH.md`, 22.2; `docs/LEARNED.md`,
  166). Of the 732 aimed changes that followed, 29 ended by the clock: four in a hundred,
  where it had been a fifth. Made again with nothing beside them and five minutes each,
  sixteen of the 29 are noticed by a test, and thirteen still end by the clock: eight of
  those never end by what they are, and five send every step to the shortest there is
  (`docs/RESEARCH.md`, 22.2).
  Tests: `a_simulator_of_a_test_that_crawls_is_stopped`,
  `a_simulator_of_a_test_that_does_its_work_is_let_be`.
- **Changes aimed at what matters most.** Beside the drawn sample, changes were aimed at
  the functions the last passes wrote or leaned on: the model of the MOSFET, the step of
  the solver, a run to a moment, the options of a test, the solving of three equations,
  the reading and the writing of a figure, and the naming of a signal. 732 changes
  in all: 629 were noticed at the first run, 70 were not, 29 ended by the clock and four
  did not build.
- **A change that was not noticed is read, and then tried.** The 70 are 68 different
  changes. Each is a line no test holds, which gets a test; or an equal case, where the
  change gives the same; or a border that only a figure made up bit by bit can stand on; or
  a change no test of that crate can see, which says where a test belongs. 45 are held by
  tests now, eleven are equal cases, nine are such borders, and three were the three
  changes of one rule, which was wrong (below). The tests that were written were then tried
  against the very changes: in a copy of the crate each change is put back behind a switch,
  and the tests are run with one switch on at a time. Without a switch all of them pass,
  and with each switch a test written for that change fails. What was called an equal case
  was tried as well, where it could be: both forms of each such line of the naming of a
  signal were put into one program and run against 60 000 signals made up for it, and
  30 000 more with waves among them. The signals tell seventeen other changes apart,
  between 17 and 39 114 times, and the eight equal cases never. And at the end the tool
  was asked again: in a fresh copy of the tree, with the new tests in it, it made the 65
  changes that are left of the 68 once more, and it notices the 45 and not the 20
  (`docs/RESEARCH.md`, 22.3; `docs/LEARNED.md`, 174).
- **A relation in place of an answer, for the oscilloscope.** Nobody can say what an
  arbitrary run of samples should be called. But its figures have to be possible, twice as
  large it has the same name and every figure doubled, twice as fast it has twice the
  frequency, and a name it was given it keeps. One test holds that over 2000 signals that a
  generator makes up, and asks that each of the nine names is given at least once
  (`whatever_the_signal_the_measure_holds_together`).
- **A place where a test makes the solver fail.** What a step does when the equations of
  one of its stages cannot be solved had never run in a test, because no circuit of the
  tests makes such a matrix. A test can ask for it now (`UNSOLVABLE`, in the tests only),
  and two tests hold what was unheld: the step is tried again shorter, and at the shortest
  step the error is given and the circuit stays at its moment
  (`a_step_that_cannot_be_solved_is_tried_again_shorter`,
  `at_the_shortest_step_equations_that_cannot_be_solved_are_an_error`).
- **A hundred rounds on a computer made busy in nine ways** (`tools/soak.py`): with nothing
  else going on, with every processor taken and with twice as many things going on as
  there are processors, each with one test at a time, with as many as there are processors
  and with four times as many; and every test once in a process of its own. After a
  hundred rounds without a failure, a test that fails more often than three times in a
  hundred would have been seen with 95 chances in 100 (`docs/RESEARCH.md`, 22.4).
  The solver's tests ran a hundred rounds without a failure, and eighteen more with the
  tests written since; the PIC's ran a hundred without one. The chip's found what the
  tool is for (next line), and ran eighteen rounds without a failure once it was mended.
- **How fast the chip of a board is, asked by itself** (the step `speed`). The soak found
  the one test of the three crates that fails on a busy computer: it asked that three
  programs run on the chip at more than 1.3 times real time by the clock on the wall,
  and failed in ten rounds of twenty-three. It measures slices of a hundredth of a second
  of the chip's time now, each at its quickest, which a busy computer does not stretch,
  and it runs in a step of its own while nothing else does (`docs/LEARNED.md`, 176).
- **The regular check has twenty-two steps**, with `second`, `figures` and `speed`.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check with its twenty-two steps, all of them
  well: 716 tests, of which 712 were seen to pass and four are never run, each with its
  reason; 679 of them as units, two to a processor; seven as somebody who has not signed
  in; the 563 sums, each held, and each figure of the page held to the page of the
  version before; the books of 1160 circuits that 115 tests ran, over 16.3 million
  steps, none of them unsettled, where the worst node kept 0.00016 of what flowed
  through it; 2403 circuits held against ngspice, all of them agreeing; the 1290 figures
  of the 68 circuits of the menu, each what its page has; the chip of a board at 2.7
  times the speed of a real one at the least; every lesson by itself and all of them in
  a row; 193 places with everything in them pressed; 3539 files with nonsense in them
  opened and run; 30 tests in a real window, off the edge of the screen; a real browser;
  the script of the club; the solver and the chips once more as a debug build, 292
  tests; clippy at its 89 remarks; what is written against what there is (the version in
  every place, 61 links and pictures, 34 tools on their page); the 1780 recordings
  against their steps; 432 crates against the list of known holes, with none; the Kislap
  that is handed out compiled without a warning, and a circuit built in it; and no long
  dash in 380 files. It took about an hour and a half, on the mains, while its owner
  worked at the computer.
- **The run before that one was not well, in two steps of twenty-two, and both were
  faults of the checking.** Clippy had one remark more than may be, on a test written in
  this pass that compared a truth with `true`. And the step that counts every test said
  that two had been run by no step: the first two tests of Kislap that are meant to
  panic. The harness writes `- should panic` after the name of such a test, and the
  reader of the step did not know that form (`docs/LEARNED.md`, 182 and 183). Both had
  run and passed, and nothing was wrong with what they test. The reader knows the form
  now, it is tried on every form the harness has each time it is asked, and the whole
  check was run again from its start.
- **After the whole check had passed, three tests were found that let the evening in.**
  The unit tests were run four times more that evening, at first to learn why the books
  of two runs of the same tests differed by one step in sixteen million. One test of a
  board with a display asks the computer the hour, and held the bar of its seconds
  against the hour it had said a moment before: across the turn of a minute the two are
  118 points apart and not two. One gave a script four keys to press and looked after
  half a second on the wall, and failed in the first two of those runs: on a busy
  evening half a second is fewer frames than four keys take. And one that reads a motor
  on pulses said, rightly, that the circuit had got through too few of them to take a
  mean over, and failed for it (`docs/LEARNED.md`, 184 to 186). All three were mended
  in the test: Kislap did what it should every time. The steps units, laws, second,
  style, docs, words and every were then run again on the mended code, and were well.
  And `laws` holds every run against the one before now, test by test: the same tests
  take the same steps, and it says which did not. At its first run it named two, and both
  have the board that asks the computer the hour.
- **One fault was found, and it was in what the oscilloscope calls a signal.** The three
  levels of a motor on pulses, each sinking by a thousandth of the swing while it lasts,
  were called a sawtooth. The rule that should have kept them from it was true of nearly
  every signal there is, and it showed as a line that could be changed three ways without a
  test, or one of 60 000 made-up signals, noticing (`docs/LEARNED.md`, 178). It says what
  was meant now: the steps of the usual size carry a ramp across half its swing at the
  least. Creeping levels are a periodic wave again, and every test that asks for the name
  of a signal passes as it did. Tests: `levels_that_creep_are_not_a_ramp`,
  `a_ramp_carries_half_its_swing`, `a_slow_ramp_is_a_ramp`,
  `seven_in_ten_steps_of_a_ramp_are_of_a_size`.
- **No fault was found in the solving itself**, and that is said because each of the
  three passes before found some. ngspice differed from Kislap in four ways, and each was
  traced to something the two programs are told differently. Beside the one rule above,
  the changes that no test noticed were lines that no test held, not lines that were
  wrong. The 1290 figures of the 68 circuits of the menu are what their page has
  (`docs/FIGURES.md`).
- **What was found was in the checking.** A count of results that nobody had asked about
  for two passes, which was one test waited for 168 times (`docs/LEARNED.md`, 166). A
  function that could be emptied without a test noticing, because it is tested where it
  does nothing (167). A test that read eight pins which were not in the circuit, and
  blamed the program (165). A sum that promised to change nothing at 25 °C and was a last
  bit out, which the test that holds that promise found before it was built in (162). A
  figure from a paper that could not be held against anything, because the paper does
  not say how it was read (170). A test that held the computer to a speed, and failed in
  ten rounds of twenty-three when the computer was busy (176). Two long jobs that were
  started side by side, each of which spoiled the other's figures (171, 177). And the
  place where a test makes the solver fail, which stood among the changes the tool makes
  to the solver until it was moved to where the tool leaves it alone (179).
- **What the check cannot say**, as before: `docs/TESTS.md`, "What no test checks".

### What these lines still leave open, said plainly

- **No real part on a real bench.** The sheet is ready and nobody has filled it in.
  ngspice is a second program with the same laws, and agrees: that says the laws are
  solved alike, and nothing of a part.
- **The three models that are Kislap's alone have no second opinion**: an op-amp, a
  regulator and an optocoupler are held to sums and to their sheets, and to no other
  program.
- **The voice was read, not heard.**
- **Only an alkaline cell rests and feels the cold.** A coin, a lithium-ion and a NiMH
  cell do not.
- **The chip of a board and the modules do not drift with heat**, a part whose sheet
  states no figure does not either, and one figure stands for a kind where real pieces
  spread. Where a sheet states how much and not which way, a way was taken: the bow of a
  regulator has its top in the middle of its range, and the voltage between the inputs of
  an op-amp rises.
- **The oscilloscope shows what a program drives on a bus**, not what the part answers.
- **The earth is smooth and of one kind**: no hill, no house, no rain, no sea.
- **The length of the clap is taken, and the microphone adds no noise of its own.**
- **Three quarters of the solver were never tried by a drawn sample.** A quarter
  was drawn and 732 changes were aimed, of the 3455 the tool can make now. The two
  overlap, and more than half of the places were tried by nothing.
- **Twenty changes that no test notices are left in what was aimed at**: eleven read as
  equal cases and nine on borders that only a made-up figure stands on
  (`docs/RESEARCH.md`, 22.3, names the lines). A reading can be wrong.
- **The aim of a click, and everything else in the application, was not tried by
  changes.**
- **The tests of the application were not run a hundred times**, and a hundred rounds
  find what fails more often than three times in a hundred, not what fails once in a
  thousand. Four runs of them on one busy evening were enough to find three tests that
  counted on the evening (`docs/LEARNED.md`, 184 to 186). The sources of the application
  wait by the clock on the wall in 230 places, and those were not read one by one.
- **His word is wanted** for the two circuits that are open to everybody, for the voice
  of G8, for the installer and the website, which are still 0.1.0, for ngspice as a tool
  on his computer, and for the tool that says which lines the tests run. Nothing of
  0.1.17 to 0.1.20 was sent anywhere.

### The next pass

What is left needs a person, his word, or more of the same work. In the order it would be
taken here: rest and cold for the other kinds of cell, from sheets that have a chart for
it; what a part answers on a bus, drawn on the oscilloscope; hills on the way of a radio,
by the edges Recommendation ITU-R P.526 has for them; the next sixteenth of the solver by
changes; the tests of the application a hundred times over, which is a night; and a clock
of its own for the bench of a test, so that `laws` can hold a run to the step.

## Version 0.1.19: the open part line by line, and every op-amp on every supply (the fourteenth message, going on)

His word of 11 December stands: "resolve the still open part. until then, we will not
release a new update. also please improve your verification checking, add things there too,
that something we might miss, so take a research on that one". 0.1.18 took the first line
of what 0.1.17 left open. This takes the others, line by line, says of each what became of
it, and then what the checking gained and what it found. **Nothing was released**: 0.1.19
is on GitHub and is packed, and that is all.

### The open lists of 0.1.18 and 0.1.17, line by line

- **"A cell that rests does not recover, cold does nothing to it, and it loses nothing on
  the shelf. At a heavy drain the model is too generous."** Done for the alkaline cells:
  the 9 V block, the AA and the AAA cell, the holder of four. Drawn on hard, a cell gives
  less. Left alone, it comes back. In the cold it gives less, and on the shelf it loses 2 %
  in a year. It is held to the handbook of its maker to a fifteenth up to half an ampere,
  steady or in pulses, at 21 °C, at 0 °C and at −20 °C (`docs/RESEARCH.md`, 20.3, has the
  table). At one ampere it is a tenth to a sixth short, and the page says so.
  Tests: `an_alkaline_cell_gives_what_its_handbook_draws`, `a_cell_that_rests_comes_back`,
  `a_cell_in_a_circuit_comes_back_when_its_load_is_taken_off`,
  `a_cell_on_the_shelf_loses_what_its_kind_loses`,
  `a_cell_is_as_cold_as_the_room_where_parts_drift_as_they_warm`.
- **"The shapes of the curves between their ends are the usual ones, from no one sheet."**
  The alkaline cells have the figures of the handbook now, read off its drawings: the lines
  of a chart are numbers in the file of the sheet. That reading found three figures of
  0.1.18 that no sheet holds (`docs/LEARNED.md`, 143). The block holds 0.62 Ah, and a fresh
  cell shows 1.62 V. The kelvins for each watt of a cell are still taken.
- **"Nothing drifts with heat."** With "Parts drift as they warm" switched on in the panel
  of a circuit, every resistor, capacitor, diode, zener, transistor, MOSFET, coil and
  winding is what it is at the temperature it has: that of the room, which can be set, and
  what its own heat adds. Each kind moves by the figure of its sheet or of its class
  (`docs/RESEARCH.md`, 16). Twenty-three sums hold it: 552 sums in 345 circuits now.
  Tests: six in `heat.rs`, `parts_drift_as_they_warm_by_what_their_sheets_say`,
  `parts_that_warm_drift_while_the_circuit_runs`.
- **"The air is one line over a flat earth."** A radio has a place on the ground, in metres
  east and north, and an antenna at a height. What the curve of the earth takes is
  Recommendation ITU-R P.526-15, section 3: nothing while the way is clear, the residue
  series behind the horizon, and a share of it between the two, so that the horizon is no
  step (`docs/RESEARCH.md`, 17). Over flat ground, well inside the horizon, it comes to the
  law of the two rays that a textbook has.
  Tests: six in `radios.rs`, among them
  `the_curve_of_the_earth_takes_what_the_recommendation_says`, to a hundredth of a decibel
  of a second working, and `the_earth_stops_a_link_that_the_place_would_let_go_on`.
- **"The bus is the hardware one."** A sketch that makes a bus pin by pin is understood by
  the parts on it, on an Arduino and on a board of the ESP32 family: the two-wire bus with
  its start, its stop and the answer in the ninth bit, and the four-wire bus in the mode
  the radios use (`docs/RESEARCH.md`, 18). Two sketches that come with Kislap do it,
  `spi-by-hand` and `i2c-by-hand`.
  Tests: four in `bypins.rs`, two in `io.rs`, and three that run the sketches against a
  radio, a display, and a modem with a sensor and a display.
- **"The half second after which a part that is fed the wrong way round ends is by the
  clock of the window."** 0.1.17 kept it so on purpose, and that was wrong: a circuit that
  was paused burned its op-amp while nothing in it moved. What a part stands is counted on
  the clock of the circuit now (`docs/LEARNED.md`, 148).
  Test: `a_part_stands_nothing_while_its_circuit_stands_still`.
- **"The audit by changes looked at one sixteenth of the solver, and the tests for what it
  found were written knowing the sample."** A fresh sixteenth was drawn: 193 of its 206
  changes were noticed at the first run. That is the fair figure, and it is lower than the
  195 of 199 that the first sample ended with. What it pointed at has tests now: a
  potentiometer by where its wiper stands, the mean of a wave, an optocoupler that rides on
  what it feeds.
- **"The level of a clap is an assumption, and the microphone has no noise of its own and
  hears the same from every side."** Read, and left as it is, each with its reason
  (`docs/RESEARCH.md`, 19). No paper gives one level for a clap, so the 110 dB at the
  microphone stay a figure that is taken. The capsule of the lessons hears the same from
  every side by its sheet: that is the part, and was never a limit. Its own noise is 6 µV,
  under what the oscilloscope shows at the scales of the lessons, and is not added.
- **Still open, and said so plainly at the end of this section:** a real part on a real
  bench, the voice that nobody has heard, and what waits for his word.

### What the checking gained

- **Every op-amp on every supply** (`the_output_of_an_op_amp_stays_inside_its_supply`).
  Each of the three op-amps of the solver, on nine supplies from 0.6 V to 30 V, with five
  voltages at its input, following and comparing: 270 circuits, of which it is asked that
  the output stay between the rails and that the books add up. It found three faults in
  the solver, each mended and each held by a test (`docs/LEARNED.md`, 149 to 151). An
  LM358 on 0.6 V stood 0.43 V below ground. A 741 on exactly 3 V, which is two cells
  either side of it, left two thirds of what flowed at the node inside it unaccounted
  for: the two halves of its model did not meet where they join. And an LM358 that came
  out of slewing was taken for settled across the bend of its input stage. No sum had
  asked for any of them, because every op-amp in a sum has supply to spare.
- **Relations in place of answers** (`docs/RESEARCH.md`, 21.1). Six relations hold the
  solver over circuits that a generator draws and nobody worked out: drawn in another
  order a circuit stands where it stood, of resistors it keeps its proportions, a network
  is the same from either end, turned over it stands turned over, made slower it does the
  same more slowly, and with half the step it is a quarter as far from the truth.
- **A second working that the check runs** (`tools/cells_second.py`). The law of an
  alkaline cell is written a second time, from the papers and not from the code, and held
  to nineteen figures read off the handbook. The regular check runs it, a test holds
  Kislap to it to half a percent, and it keeps the SHA-256 of each sheet it read.
- **Changes aimed at what was just written** (`docs/RESEARCH.md`, 21.4). 122 changes were
  made on purpose in the functions this version wrote in the solver, one at a time. 105
  were noticed at the first run. Ten more are noticed by tests that were written for them.
  Of the seven that are left, six are comparisons that take their equal case to the other
  side and change nothing that can be measured, and one is held by a test of the
  application.
- **Figures that move from one version to the next** (`docs/RESEARCH.md`, 21.6). The page
  of sums of 0.1.19 was held against the page of 0.1.18, figure by figure. Of the 521 sums
  that stand on both, 519 give what they gave. Two had moved and nothing had said so. The
  amplifier of his comparison with its two supplies changed over gave 28 mV, the figure he
  saw on his own screen, and gives 3 mV: the mending of the 741 above moved it. A coin
  cell lasts 1240 h where it lasted 1242 h, by what it now loses on the shelf. Both are
  right, and both are written down with their reason (`tools/sums-moved.txt`, and the end
  of `docs/CALCULATIONS.md`). From now on the regular check holds every figure of a run
  against the page, and the page is not written again over a figure that moved without a
  reason (`docs/LEARNED.md`, 155).
- **A sheet for a real bench** (`docs/BENCH.md`, written by `tools/bench_sheet.py`).
  Fourteen circuits of the page of sums that can be built from the box of the club, each
  with what Kislap shows and room for what a meter shows, and how a cell comes back after
  ten minutes on a load. What Kislap shows is read from the page of sums, and the regular
  check says when the two no longer agree: it did, on its first run
  (`docs/LEARNED.md`, 152).
- **The books hold the node inside an op-amp** in every circuit the tests of the solver
  run, to a thousandth of what flows there. That is what rang on the 741 above.
- **Tests that count on a quiet computer** (`docs/RESEARCH.md`, 21.8; `docs/LEARNED.md`,
  158). The first whole check of this version ran while its owner worked at the computer,
  and two tests failed that pass when nobody does: one allowed a board a second of the
  circuit's time to answer a browser, the other four seconds by the wall for a name on the
  scope. Both now ask whether the thing has happened. And the check no longer waits for a
  busy day to find the next one: the units are run two to a processor, so that every test
  has a busy computer every time. All 360 of the application pass that way.
- **A name with two borders** (`docs/LEARNED.md`, 159). The second of those tests, written
  anew, printed what the scope said: a sine and a repeating signal by turns, eight changes
  in three seconds, for the generator of the rectifier of the lesson that designs a supply.
  A signal on a border keeps the name it came with now (`analyze_after`). A test moves a
  signal a hair to either side of both borders forty times, and another runs each of the 64
  circuits that come with a probe on them and lets none be called two things by turns.
- **A click that is aimed again when it lands** (`docs/LEARNED.md`, 160). A window that was
  made larger in the middle of a wire gave a circuit a ninth wire. A script now asks where
  a place is in every frame, the view is not fitted under a held button, and the windows of
  the tests are made off the edge of the screen (`--aside`), where nobody can press, type
  or drag in them and they are in nobody's way. A test changes the size of the window at
  every frame of every click in turn.
- **Every crate's tests are run to their end** (`docs/LEARNED.md`, 161): one failing test
  had kept the fifteen of Kisla's crate from being run at all. And a crate that its authors
  took back between two runs was seen by the check, and replaced.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check with its nineteen steps, all of them well:
  643 tests, of which 639 were seen to pass and four are never run, each with its reason;
  607 of them as units, two to a processor; the 552 sums, each held, and each figure of
  the page held to the page of the version before; the books of 1070 circuits that 108
  tests ran, over 12.3 million steps, none of them unsettled, where the worst node kept
  0.00016 of what flowed through it; every lesson by itself and all of them in a row; 193
  places with everything in them pressed; 3539 files with nonsense in them opened and run;
  30 tests in a real window, off the edge of the screen; a real browser; the script of the
  club; the solver and the chips once more as a debug build, 232 tests; clippy at its 89
  remarks; what is written against what there is (the version in every place, 61 links
  and pictures, 31 tools on their page); the 1780 recordings against their steps; 432
  crates against the list of known holes, with none, and none taken back; the Kislap that
  is handed out compiled without a warning, and a circuit built in it; and no long dash
  in 370 files. It took 97 minutes, on the mains, while its owner worked at the computer.
- **The run before that one was not well, and most of what this section says of the
  checking comes from it.** Four steps of nineteen failed: two tests that count on a
  quiet computer, a window that somebody made larger in the middle of a wire, and a crate
  its authors had taken back; the step that counts every test then said that fifteen
  tests had not been run at all (`docs/LEARNED.md`, 158 to 161). One of the two tests,
  written anew, showed a name on the scope that went to and fro. Each was mended at its
  cause, and the whole check was run again from its start.
- **Between the two runs**: the 360 tests of the application two to a processor, all
  well; the 30 tests of the window with their windows off the screen, all well; the
  tests of the scope's reading in the solver; and the three new tests of the look by
  themselves, with what they saw printed.
- **By eye**: the picture the failed test had kept of its circuit, in a window that filled
  the screen, with the wire that runs a step too far.
- **What it does in the application**, read off its state and off what a test printed: the
  ninth wire ran from (−6, 4) to (−7, 4); and the scope calls the generator of the
  rectifier a sine before the switch is closed, while two values are changed, and after
  it, once.
- **The check on GitHub** was well for 0.1.18 (run 29).
- **What nobody has heard** is as it was: no step of a lesson was added.

### What these lines still leave open, said plainly

- **No real part on a real bench.** The sheet for it is ready and nobody has filled it in.
  Everything here holds Kislap against sums, against papers and against itself.
- **The voice was read, not heard.** As before: nothing here can hear, and no step of a
  lesson was added.
- **Only an alkaline cell rests, feels the cold and has the curves of its handbook.** A
  coin, a lithium-ion and a NiMH cell give what the drain takes at any temperature, and an
  AAA cell and the block take the pace of the AA cell (`docs/RESEARCH.md`, 20.4).
- **An op-amp, a regulator, a 555, the chip of a board and the modules do not drift with
  heat**, and one figure stands for a kind where real pieces spread.
- **A PIC has no bus by hand**, the four-wire bus by hand has one mode of four, and the
  oscilloscope shows what a sketch drives on the wires, not what the part answers on them.
- **The earth is smooth and of one kind**: no hill, no house, no rain, no sea.
- **The clap is a figure that is taken**, and the microphone adds no noise of its own.
- **Seven eighths of the solver were never tried by changes.**
- **Only the border of a sine has two sides.** A square wave that is nearly a pulse train,
  a ripple that is nearly a tenth of its level and a triangle that is nearly a repeating
  signal can still be called two things by turns. The watch over the 64 circuits that
  come with a probe found none, at the values they come with.
- **What was written last was not tried by changes.** The border of a sine and the aim of
  a click have tests of their own, and no change was made to either to see whether the
  tests notice.
- **No test is run a hundred times.** Two to a processor is a busy computer, not every
  busy computer: a test that fails once in a thousand runs is still not found.
- **What a circuit gives where no sum is written down** can still move unseen from one
  version to the next.
- **A window opened on his screen once**, for half a minute, when a job was started
  another way than every job before it (`docs/LEARNED.md`, 153). The windows of the tests no longer come
  up there at all: they are made off the edge of the screen (`--aside`).
- **Two circuits more are open to everybody, G8 waits for his answer, and the installer
  and the website are still 0.1.0**, by his word. Nothing of 0.1.17, 0.1.18 or 0.1.19 was
  sent anywhere.

### The next pass

What is left of the open part needs a person or his word: a bench, an ear, and his
decisions. What can still be done here without them, in the order it would be taken: the
figures of the example circuits written down, so that they too are held from one version
to the next; another eighth of the solver by changes; rest and cold for the other kinds of
cell, where their sheets have a chart for it; drift for the op-amp and the regulator from
the figures of their sheets; and a bus by hand on a PIC.

## Version 0.1.18: a battery that runs down, and tests that wait by the clock of the circuit (the fourteenth message, going on)

His word of 11 December stands: "resolve the still open part. until then, we will not
release a new update. also please improve your verification checking". 0.1.17 took the
open list of 0.1.16 and left a shorter one. This is the first line of that: no battery ran
down. **Nothing was released**: 0.1.18 is on GitHub and is packed, and that is all.

### Done, each tried by a test

- [x] **Cells and batteries that run down**: eight parts in a group of their own for the
  members of the club. A 9 V block, an AA and an AAA cell, four AA cells in a holder, a
  coin cell, a lithium-ion cell and two of them in a row, a NiMH cell. Each is a voltage
  with a resistance inside it, and both follow what is left in it: the voltage along the
  curve of its kind, the resistance with the square of what has been taken
  (`docs/RESEARCH.md`, 15, has every figure and where it is from).
  Tests: `a_cell_gives_less_and_keeps_more_inside_as_it_empties`,
  `a_fresh_cell_under_a_load_stands_where_the_sum_says`.
- [x] **The harder it is drawn on, the less it gives.** A 9 V block gives 584 mAh on
  300 Ω, 542 on 70 Ω and 386 on 20 Ω before it is under 4.8 V. Those three figures were
  worked a second time outside Kislap, and the two agree to a hundredth. Against the chart
  of its sheet the model is fair at 25 mA and a sixth too generous at 300 mA, which is
  said in `docs/RESEARCH.md`, 15.3, and in the panel of the block.
  Test: `a_block_of_nine_volts_holds_less_the_harder_it_is_drawn_on`.
- [x] **It ends.** Past the share its sheet counts a cell has 3 % more, over which its
  voltage falls away, and then nothing comes out of it. A dead block still reads a volt
  and a half on a meter, as a real one does.
  Test: `a_cell_that_is_spent_gives_nothing`.
- [x] **It is charged if it is of a kind that is.** A current into a lithium-ion or a NiMH
  cell fills it. A current into an alkaline cell or a coin does not, and the cell says
  what that does to a real one. A lithium cell that is full and still fed says that a
  charger stops there.
  Test: `a_cell_fills_again_only_if_it_is_of_a_kind_that_is_charged`.
- [x] **A change to the drawing does not put a fresh one in.** It goes on from what was
  left. Another share set on it, or "Put another in", is another cell.
  Test: `a_cell_goes_on_from_what_was_left_when_the_circuit_is_changed`.
- [x] **Its panel**: "Starts at" (how full it is put in), "Runs down" (not at all, as on a
  bench, an hour in a minute, an hour in a second), "Put another in", and under "Right
  now" what it gives, what stays inside it, what is left, and how long that lasts at this
  drain. A script sets the same: `set BT1=left:50|pace:3600|fresh:1`.
- [x] **A circuit that shows it**: "A battery that runs down" (`rundown`). A 9 V block
  feeds an LED through 330 Ω with a voltmeter across it, an hour in every second: 23 mA at
  first, a day and a half until nothing is left, and the knee at the end is on the
  oscilloscope. Kislap has 68 circuits now, 41 of them for members.
- [x] **Ten sums more are held** (`docs/CALCULATIONS.md`, "Cells and batteries"): what a
  load gets from a fresh block and from one that is half empty, from two cells in a row,
  from two side by side, from a holder of four; and how long a coin cell and a lithium-ion
  cell last, where the book takes the voltage printed on the cell and is within six per
  cent. 529 sums in 324 circuits.
  Test: `cells_give_what_is_reckoned_and_last_about_as_long`.
- [x] **Its lessons** are those there are about a battery: how long one lasts, what is
  inside it, a tester for one. A lesson of its own with a voice was not made.

![A 9 V block feeds a light, an hour in every second: after sixteen hours it is at 7.37 V](pictures/0.1.18/rundown.png)

![The same block at the end: its voltage falls away, and the light with it](pictures/0.1.18/rundown-end.png)

### What the checking gained

- **Tests that wait by the clock of the circuit.** Run three times on a computer that was
  half taken by other work, the tests failed three times, each time in another place: a
  motor that was "settled" while its current still fell, a lamp read while it warmed up, a
  panel that jumped. One cause: the seconds a circuit was given to settle were those of
  the clock on the wall, and the circuit had got through a fifth of its own time in them.
  `Stage::settle` now waits for the circuit itself. The three that failed use it, and four
  more that waited the same way
  (`docs/LEARNED.md`, 137). The whole of the tests then passed on the same busy computer.
- **A figure worked a second time, held to a hundredth.** What a 9 V block gives on three
  loads was a range that a test allowed. It is now the figure of a second working, done
  outside Kislap in steps a twentieth as long.
- **A model run to its end.** The first model of a cell had no end: an empty block lit an
  LED for ever. No test had asked (`docs/LEARNED.md`, 138).
- **The window of the look grew with the list of parts**, as its own test told it to
  (`docs/LEARNED.md`, 139).

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check with its nineteen steps, all of them well
  the first time: 591 tests, of which 587 were seen to pass and four are never run, each
  with its reason; the 529 sums, each held; the books of 1032 circuits that 102 tests ran,
  over 12.0 million steps, none of them unsettled, where the worst node kept 0.00016 of
  what flowed through it; every lesson by itself and all of them in a row; 193 places with
  everything in them pressed; 3520 files with nonsense in them opened and run; 30 tests in
  a real window; a real browser; the script of the club; the solver and the chips once
  more as a debug build, 203 tests; clippy at its 89 remarks; what is written against what
  there is (the version in every place, 59 links and pictures, 28 tools on their page);
  the 1780 recordings against their steps; 432 crates against the list of known holes,
  with none; the Kislap that is handed out compiled without a warning, and a circuit
  built in it; and no long dash in 360 files. It took 66 minutes, on the mains.
- **Before that, the whole of the application's tests three times** while the work went
  on, on a computer half taken by other work. That is where the three failures came from
  that `Stage::settle` answers (`docs/LEARNED.md`, 137).
- **By eye**: the two pictures of the circuit, after sixteen hours of its own time and at
  its end.
- **What it does in the application**, read off its state: the block stands at 7.37 V
  after sixteen hours with the light still on, and at its end its voltage falls away and
  the light with it.
- **The laptop ran down while a check ran** (`docs/LEARNED.md`, 141). The work was put on
  a branch and sent to GitHub with seven hundredths of the battery left, and the check
  was run again from its start on the mains.
- **The check on GitHub** was well for 0.1.17 (run 28).
- **What nobody has heard** is as it was: no step of a lesson was added.

### What these lines still leave open, said plainly

- **A cell that rests does not recover, cold does nothing to it, and it loses nothing on
  the shelf.** At a heavy drain the model is too generous (`docs/RESEARCH.md`, 15.3, 15.4).
- **The shapes of the curves between their ends are the usual ones**, from no one sheet,
  and the kelvins for each watt of a cell are taken, not measured.
- **Nothing drifts with heat**, the air is one line over a flat earth, and the bus is the
  hardware one: the rest of the list of 0.1.17, which stands as it is written there.
- **No real part on a real bench**, and nothing of this was sent anywhere.

### The next pass

In this order: radios that stand anywhere on a plane, and the horizon (the method is
ITU-R P.526-15, 3.1.1 and 3.2, and it is read); a bus that a sketch makes pin by pin;
drift with heat, as a switch beside "parts as they are bought"; a fresh sixteenth of the
solver for the audit by changes.

## Version 0.1.17: the open part, and checks that check the checks (the fourteenth message)

On 11 December he wrote: "resolve the still open part. until then, we will not release a
new update. also please improve your verification checking, add things there too, that
something we might miss, so take a research on that one." The open part is the list that
closes the section on 0.1.16 below. This section goes through that list line by line,
then says what was added to the checking and what the new checks found. **Nothing was
released**: not to the Store, not as an installer, not on the website. 0.1.17 is on GitHub
and is packed, and that is all.

### The open list of 0.1.16, line by line

- **"With parts as they are bought no sum is held."** Held now. Six draws of pieces of
  three circuits (a divider, a filter at its corner, an amplifier) are each held twice:
  between the worst cases that the tolerances alone give, reckoned by hand, and to the
  thousandth with the pieces as they came, measured one by one. 36 sums more: 519 in 317
  circuits (`byhand.rs`, `docs/CALCULATIONS.md`).
- **"Only the op-amp says that it is fed the wrong way round."** A regulator, a timer and
  a comparator say so now, in the panel, in the overview and at the pins, and burn after
  half a second with the reason. On the way a fault of 0.1.16 came out: the count of how
  long a chip had stood too much was taken off again in the frame that added to it, and
  no 555 or comparator had ever burnt of anything. The half second is still by the clock
  of the window, on purpose: it is the time a person needs to read the warning, not a
  property of the part.
- **"The rest of L1: 27 lessons."** All 27 are written, spoken and played: 199 lessons in
  1780 steps. Twelve circuits were drawn for them, and one part was made, because two of
  the modules listen and Kislap had nothing that hears: an electret microphone.
- **"Nobody has listened to the 182 new steps."** Every recording there is, 1780 of them,
  was written down by a recogniser from the bytes that are in the application, and what
  it heard is kept beside the recordings and held in the regular check. How the voice
  sounds is still his to judge: nothing here can hear.
- **"A lesson of the club cannot be watched by somebody who is not signed in."** Kept, by
  his earlier word that what is the club's is for its members. It is his to change.
- **Still open, and said so plainly at the end of this section:** a real part on a real
  bench, drift with heat, the limits of 0.1.15 (the air, the bus, a battery that runs
  down), and what waits for his word (the voice of G8, the installer, the website).

### Done, each tried by a test

- [x] **The books of every circuit** (`kislap-sim`: `Simulator::keep_books`, `Ledger`;
      `kislap-app`: `laws.rs`). A simulator solves its equations to a tolerance and then
      says, device by device, what flows into each leg and what is turned into heat. The
      two are worked out in two places and can differ. So at the end of every step what
      is said is held to what no circuit can break: nothing collects at a node, nothing
      collects in a device, and the power into a device is its heat and the rate at which
      what it holds grows. Every bench that a test of the application sets up keeps these
      books, and a circuit whose books are out fails its test (step `laws` of the check).
      The first time they were read they found two faults that every reading had hidden:
      a step a millionth of a billionth of a second long, between two clocks that meant
      the same moment, after which the current of every capacitor was noise (`NO_STEP`,
      `a_moment_to_stop_at_that_is_a_hair_away_is_reached_without_a_step`); and a solving
      that was taken for settled when no node moved by a thousandth of its voltage, which
      is twelve millivolts at twelve volts, and a junction on that node passes half as
      much again for them (`JUNCTION_VOLTS`, `CHANNEL_VOLTS`, `CLOSE_TRIES`).
- [x] **The node inside an amplifier, and a third fault.** The laws above are held at the
      legs of a device. An op-amp has a node of its own inside, where its gain is made,
      and what goes on there shows at no leg. The new lesson on the intercom ran at three
      hundredths of the speed of a watch while its amplifier clipped, and the books said
      nothing. The cause: where the output reaches the end of its swing, something holds
      that node, and it begins to hold at a corner. A try that set out on one side of the
      corner and came down on the other was taken for the answer, a third of a millivolt
      from where anything held it; the next step put it back, and the one after let it go
      again. The solver followed that at fifteen nanoseconds a step for as long as the
      amplifier clipped: 2 085 600 steps for a twentieth of a second, where 4919 do. It
      needed a battery to show: on a supply that does not move, the end of the swing does
      not move, the guess a solving sets out from is on the right side, and so every test
      with an amplifier in it had passed. Mended in two places. A solving is now asked of
      the op-amp too how far its node went past its swing (`CLAMP_VOLTS`,
      `an_op_amp_says_how_far_its_gain_node_went_past_its_swing`). And the books sum what
      flows into that node as well (`Ledger::inner_share`,
      `the_books_ring_when_the_node_inside_an_amplifier_is_out`): with the mend taken out
      again they say 0.98 of what flowed there was out, and with it they say nothing.
      `an_amplifier_that_clips_is_followed_at_the_pace_of_its_signal` counts the steps,
      on two batteries with their resistance inside.
- [x] **Circuits that nobody drew.** Four hundred circuits of resistors and sources, and
      a hundred and twenty of coils and capacitors, are thrown by dice with a fixed
      seed and solved twice: by the solver, and by node equations written out a second
      time in the test itself, with nothing of the solver in them. The two have to agree
      (`circuits_that_nobody_drew_stand_where_the_node_equations_put_them`,
      `circuits_of_coils_and_capacitors_that_nobody_drew_swing_as_their_phasors_say`).
- [x] **What the tests do not notice, counted** (`cargo mutants`, on a sixteenth of the
      solver). 200 lines were changed one at a time (a minus for a plus, a result
      replaced by a fixed number) and the tests run after each: 155 changes were noticed,
      44 were not, one did not compile. That is 78 in a hundred. Thirty tests were
      written for the 44 (`audit.rs`, `sim/inside.rs`): 195 of 199 are noticed now, and
      the four that are left change nothing that can be measured (`docs/TESTS.md` names
      them). Among the new tests: every slope that a part writes into the equations is
      held against the difference of the current it writes, in 33 cases; the books are
      given a cooked figure and have to ring; a solver that is allowed too few tries has
      to say how often it did not settle. They found two small faults on the way:
      "-0k5" was read as plus 500, and a regulator that is shut lost its leak in the
      rounding of 25 A.
- [x] **Twenty-seven lessons**, one for each line that `docs/LESSONS.md` had left (225
      steps). For the ESP32: a live page (`esp-socket`), boards on one Wi-Fi
      (`esp-boards`), board to board (`esp-now`). For the parts of 0.1.5: `comparator`,
      `bridge-rectifier`, `transformer`, `fuse`, `jfet`, `thyristor`, a supply from the
      wall (`ex-supply`) and a comparator that decides (`ex-threshold`), part by part.
      For what moves: `motor-figures`, `motor-pulses`, `ex-servo`. For the radios:
      `net-label`, `spi-wires`, `lora-registers`. And ten modules to build:
      `touch-switch`, `water-alarm`, `battery-tester`, `continuity-tester`, `heat-fan`,
      `line-sensor`, `servo-tester`, `tone-decoder`, `clap-switch`, `intercom`. Every
      figure a lesson says was measured on its circuit before it was written, and the
      two that were written last were played once more, command by command, and read off
      again.
- [x] **Twelve circuits to open** (`examples.rs`; 67 now, 27 for everybody and 40 for the
      club): a fuse, a JFET, a latch with a thyristor, a touch switch, a water alarm, a
      battery tester, a continuity tester, a fan that follows the heat, a servo tester, a
      tone decoder, a clap switch and an intercom. The touch switch and the water alarm
      are for everybody.
- [x] **An electret microphone**, the CMA-4544PF-W, by the figures of its sheet: 6.3 mV
      for a pascal across 2.2 kΩ, and 0.3 mA at rest (`units.rs`, family `MK`). Its panel
      sets the sound at it in decibels and its pitch, and a button claps: 110 dB for a
      fiftieth of a second. That a clap beside a microphone is 110 dB is an assumption,
      and the code says so. It has a symbol, a shape in 3D and a footprint, a tile in the
      palette, and three words for a script (`set MK1=sound:70`, `tone:440`, `clap:1`).
      151 part numbers in 26 families now.
- [x] **The voice, heard as it is in the application** (`tools/check_voice.py`,
      `assets/voice/heard.json`, step `voice` of the check). For a year the recogniser
      had listened to the plain recording each packed one was made from, which is not
      what anybody hears and lay in a folder that is nobody's to keep. It unpacks the
      bytes of the application now. What it heard is kept for each recording with the
      mark of its bytes, and a recording that was never heard, or was made again since,
      fails the check. Two things are asked of what was heard: that it is like the words
      of its step, and that its figures are the figures of the step, all of them and in
      their order. Nine words in ten can be right while the tenth is the 4.7 of 4.7 kΩ.
      What each recording was made from is kept with it too (`recipes.json`), so that it
      is known on any computer which steps have to be spoken again.
- [x] **The crates Kislap is built from, held against the list of RustSec** (step `deps`,
      `tools/deps_check.py`, `tools/deps-known.txt`). The first run found three holes in
      the crate that reads JSON, which reads the files of circuits and the answer of the
      club's list, both from outside. It was updated. Five crates that are no longer
      looked after are written down with the reason each does not reach Kislap for
      Windows.
- [x] **Three steps of the check that look at Kislap another way**: `debug` (the tests of
      the solver and of the chips built as a debug build, where a sum that overflows
      stops), `style` (what clippy remarks on, against the count written down: 89), and
      `docs` (the version in every place that says it, every link and picture, the
      listing of the Store within its lengths).
- [x] **Smaller things, each with its test.** What is wrong with a part is said at the
      top of the overview, where it stood below the description and out of sight. A test
      that asked for a figure before the circuit had answered once failed one run in
      three on a busy computer; it waits now. Five steps were written another way, because
      a recogniser wrote a share down without its end in them ("thousands" for
      "thousandths" three times, "hundreds" for "hundredths", "millions" for
      "millionths"), and that is a million million times as much at the worst. The 54
      other steps that say such a share were heard with it. RF24, the library most sketches for the nRF24L01+
      use, is under the GPL and cannot come with Kislap, which may not be sold; NRFLite,
      under the MIT licence, does, and the README says so.
- [x] **A line of working that ran off its sheet.** A sheet writes a line as large as
      there is room for and no smaller than ten points; a line that is too wide even then
      was cut off at the edge, and what was cut off is the end of the sum: its answer.
      Twenty-one lines in twelve lessons were, all of them in lessons of 0.1.16 and
      0.1.17, and no check read a sheet as far as its edge. It was seen in a picture of
      the intercom lesson. `every_line_of_every_sheet_fits_its_sheet` measures every line
      of the 77 sheets, 263 of them, with the application's own letters; the lines say
      the same in fewer words, and every sum on them is still worked again (`sums.rs`).
      Counting them brought out a second fault: in four of the new lessons the last line
      of the sheet was written by no step, in two of them because the steps counted
      their lines from nought. `every_line_of_every_sheet_is_written_by_a_step` holds
      every lesson to its last line now.
- [x] **The check of the voice, checked.** Of the fourteen lines it first rang for, seven
      were its own reading: "a hundred and twenty" read as 100 and 20, "a twenty-fifth"
      as 20 and 5, "2003" said in full, "three zeros". A figure said in several words is
      one figure now, and the reading is tried each time the voice is checked
      (`tools/check_voice.py --try`): 30 texts it has to bring to the same words, and 9
      pairs, of which it has to ring for four. Two steps were said another way and heard
      again. Five lines in which the recogniser wrote a word that sounds the same were
      read, and stand with the reason in `assets/voice/by_ear.json`.

### How heavy it is

- The twelve new circuits ask no more of the solver than the others. The heaviest is the
  intercom: 64 000 steps for a second while somebody talks, the speed of a watch.
- An amplifier that clips: 4963 steps for a twentieth of a second with a raised voice,
  where it took 254 785, and at a shout 5427 where it took 1 744 116.
- The tests of the solver: 106, in three seconds. The whole of the application's: 330 that need no window, in eight minutes, and 30 in a window, in six.
- The audit by changes took eighty minutes for its first round and is not part of the
  regular check: it is run by hand, into `target-next`.
- The voice: 1780 recordings, 4 hours and 36 minutes, 198.8 MB. The recogniser needs
  about seven seconds for each, once.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check, which has nineteen steps where it had
  thirteen: 584 tests, of which 580 were seen to pass and four are never run, each with
  its reason; the 519 sums, each held; the books of 1004 circuits that 96 tests ran, over
  11.8 million steps, none of them unsettled, where the worst node kept 0.00016 of what
  flowed through it and nothing collected in a part or inside an amplifier; every lesson
  by itself and all of them in a row; 192 places with everything in them pressed (eight
  more than before); 3463 files with nonsense in them opened and run; 30 tests in a real
  window; a real browser; the script of the club; the solver and the chips once more as
  a debug build, 203 tests; clippy at its 89 remarks; what is written against what there
  is (the version in every place, 56 links and pictures, 28 tools on their page); the
  1780 recordings against their steps; 432 crates against the list of known holes, with
  none and five remarks that were looked at; the Kislap that is handed out compiled
  without a warning, and a circuit built in it; and no long dash in 360 files. It took
  65 minutes.
- **Three of the nineteen steps were not well the first time, for one cause.** Two
  circuits of 0.1.17, the touch switch and the water alarm, are made of nothing but the
  parts of 0.1.0, and a test holds that the lock follows the parts: a circuit with
  nothing of the club in it is open to everybody. Two checks outside still held somebody
  who is not signed in to the 25 circuits of the first Kislap: a test in a real window,
  and the step that looks at the program that is handed out. They were right to ring.
  What a guest has is a decision, and it had been moved without them (`docs/LEARNED.md`,
  136). They say 27 now and name the two, the three steps were run again and are well,
  and it is said below as his to take back.
- **Before that, the long tests one at a time**: the whole of the application's tests
  four times while the work went on. One of those runs found a test that failed one time
  in three (132).
- **Every new check was tried on something wrong first**: the books on a cooked figure,
  the check of the slopes on a slope a hundredth out, the check of the documents on a
  link that points at nothing, the reading of the voice on four figures heard as others.
  The mend of the amplifier was taken out again to see its law fail.
- **By eye**: the four pictures of the README, and the sheets of the clap switch and of
  the intercom after their two mends: every line to its end, and the last line written.
- **What they do in the application**, read off its state. The clap switch: the
  microphone stands at 5.82 V and takes 0.32 mA, the transistor is on with 0.11 V at its
  collector, and after a clap the LED has 18.7 mA and keeps it until the switch is
  opened. The intercom: 2.73 V and 0.31 mA at rest; somebody talking at 65 dB puts
  0.36 V on the speaker; a raised voice at 80 dB is clipped at 0.93 V, and the
  application keeps the pace of a watch there, where it ran at three hundredths of it;
  with C2 taken out the voice is seven times weaker, 0.05 V, and comes back with it.
- **The voice, by a recogniser** (`tools/check_voice.py`): all 1780 recordings, from the
  bytes that are in the application. Fourteen lines came back to be looked at. Seven
  were the check's own reading of figures (134), two were said another way and heard
  again, and five were read and passed, each with its reason.
- **The check on GitHub** was well for 0.1.16 (run 26) and for the first half of this
  version (run 27).
- **What nobody has heard** is as it was, and more: the sounds of 0.1.14, the two voices
  of G8, the 182 steps of 0.1.16 and the 225 of 0.1.17 are his to listen to.

### What these lines still leave open, said plainly

- **No real part on a real bench.** Everything here holds Kislap against sums, against
  itself and against equations written twice. Nothing was measured with an instrument,
  and nothing in this folder can do that. `docs/CALCULATIONS.md` lists what a meter
  should read in 317 small circuits, for whoever has the parts and a meter.
- **Nothing drifts with heat.** A part gets hot and burns; its value does not move on the
  way there.
- **The limits of 0.1.15 stand**: the air is one line over a flat earth, the bus is the
  hardware one, no battery runs down.
- **The half second** after which a part that is fed the wrong way round ends is by the
  clock of the window.
- **The audit by changes looked at one sixteenth of the solver**, and the tests for what
  it found were written knowing the sample. A fresh sixteenth would be the fair figure.
  The four changes that are left unnoticed are in `docs/TESTS.md`.
- **The voice was read, not heard.** A recogniser wrote every recording down, and what it wrote has
  the words and the figures of its step. Nothing here can hear: whether a word is said
  well is his to judge. Five lines in which it wrote a word that sounds the same ("to"
  for "two", "2" for "too", "8 chess" for "HS", "200 one" for "201") were passed by
  reading them, each with its reason in `assets/voice/by_ear.json`.
- **The level of a clap** is an assumption (110 dB at the microphone), and the microphone
  has no noise of its own and hears the same from every side.
- **Two circuits more are open to everybody**: the touch switch and the water alarm,
  because they hold nothing of the club and the lock follows the parts. Somebody who is
  not signed in has 27 circuits where the first Kislap had 25, and 45 tiles as before.
  Whether the club keeps every new circuit to itself is his to say.
- **G8** waits for his answer, and **the installer and the website are still 0.1.0**, by
  his word. Nothing of 0.1.17 was sent anywhere.

### The next pass

What is left of the open list, in the order it will be taken: a battery that runs down;
radios that stand anywhere on a plane, and the horizon; a bus that a sketch makes pin by
pin; drift with heat, as a switch beside "parts as they are bought". A real bench is his
or the club's to bring.

## Version 0.1.16: lessons that design a thing, and the sums of the textbook held against the bench (the twelfth message, and a thirteenth)

The twelfth message stands: "dont stop until you finish the still not done section. and
include those app lessons. specially the application types which tackles an application
problem where it introduces concepts and solving along the way until you finally build
the finish one." This is L1, the last part of what was still not done, written as he
asked for it: a lesson that begins with a need, brings in each idea and each sum where
it is wanted, and ends with the thing built and measured.

On 10 December he sent a thirteenth, with a picture of two programs side by side that he
had written "di nagtutugma" on (they do not agree): "can you also check this comparison?
is it really not a match? also try to add to the verification check all of the circuit
calculations if it is actually working as intended." Both halves are answered here. He
has not said A, B or C for the voice (G8): it is as it was, and the 182 new steps are
spoken in the voice the others have.

### The comparison: the two agree, and the circuits were not the same one

His picture is an inverting amplifier: R1 10 kΩ, R2 20 kΩ, a sine of 1 kHz and 2 V from
peak to peak. The other program, with its op-amp of five terminals on ±12 V, shows 3.99 V
from peak to peak at the output. Kislap, with an LM741 on two batteries of 15 V, showed
28.0 mV.

- **Where they differ.** In the other program the symbol of the op-amp had been turned
  over, so that its lower supply pin is the positive one. Kislap draws the positive pin
  above and the negative below, and the circuit was drawn as the picture looked: the
  battery that should feed V+ fed it with −15 V, and V− had +15 V.
- **Measured**, by a test that stays in the suite
  (`byhand::the_amplifier_of_the_comparison_gives_what_the_other_program_gives`), with
  the parts as they come off the palette. Wired as the other program is, on ±15 V and on
  ±12 V: 3.98 V. By hand it is 2 V × 20 000 / 10 050 = 3.9801 V, for the generator of
  Kislap has 50 Ω of its own, as the one on a bench has. With a generator of no
  resistance, as the other program's is: 4.00 V, which is the sum of the book. The other
  program's 3.99 V lies between the two. With the two supplies exchanged: 28.0 mV, his
  picture to the tenth of a millivolt.
- **What was wrong with Kislap** was not a figure. It was that an amplifier drawn right
  and fed wrong gave a few millivolts and no word of why. See the fourth line of what
  was done.
- **What was not done:** the other program was not run. Its figure is read off his
  picture.

`docs/pictures/0.1.16/the-amplifier-of-the-comparison.kislap` is the circuit, to open
and try.

### Done, each tried by a test

- [x] **Nineteen lessons** (L1; `lessons.rs`, with their drawings as data). Fifteen
      design a thing, each from the need to the circuit measured: a switch for a lamp
      that a board works (`design-relay`, 12 steps), a dimmer for a 12 V lamp
      (`design-dimmer`, 12), a blind that opens half way (`design-blind`, 9), a supply
      for a servo arm (`design-arm`, 10), one arm of a drone (`design-drone`, 11), the
      drive of a small robot (`design-robot`, 9), a dimmer for a lamp on the mains
      (`design-mains`, 9), a counter for a door (`design-counter`, 8), a radio link for
      thirty metres (`design-link`, 10) and one for three kilometres (`design-tank`, 10),
      a lamp that a phone switches (`design-page`, 9), a switch and a lamp that do not
      know each other (`design-broker`, 9), a clock that sets itself (`design-clock`, 9),
      an alarm for a parcel that tilts (`design-tilt`, 9), and a sine wave out of pulses
      (`design-sine`, 9). Four are about a part or a board: the regulator with three legs
      (`regulator`, 10), the 555 (`timer-555`, 9), the relay and the diode across its
      coil (`relay-diode`, 9), and the ESP32 (`esp32`, 9). That is 182 steps, and 172
      lessons in 1555 steps now. Where there is a wrong choice that people make, the
      lesson makes it and shows what comes of it: the red board with the IRF520 that is
      sold for the job keeps too many volts at 5 V and burns under a brake lamp, and the
      board with the D4184 is put in its place; a servo on the 5 V of a board pulls the
      supply down until the board starts again, and a supply of its own cures it. Every
      sum on a sheet is worked again by the machine (`sums.rs`), every step is played and
      read (`looks.rs`), and every step has a recording of exactly its words
      (`voice.rs`).
- [x] **Eight things more to design** (`apply.rs`): a lamp switched from a phone (seven
      stages), a switch and a lamp that do not know each other (seven), a clock that
      sets itself (seven), a dimmer for a lamp on the mains (seven), two wheels for a
      small robot (eight), an alarm for a parcel that must stay upright (seven), a count
      of who comes through a door (seven), and a sine wave from a pin that knows on and
      off (seven). Each stage has its idea, its method, its sums and where the three
      books teach it, and leads to the lesson and the circuit it belongs to. 33 things
      to design in 194 stages now, and 165 of the 683 sections of the three books put to
      use, where there were 142.
- [x] **A lock on the lessons of the club** (`club_lesson` and `has_lesson` in
      `edition.rs`, `shell.rs`). A lesson that begins with a circuit of the Arcade Club
      cannot be watched without that circuit, and is the club's as the circuit is: 18 of
      the 172. Where nobody is signed in they are shown with a lock, and a press on one
      opens the page where a member signs in and says which lesson asked for it; nothing
      is asked about unsaved work, for nothing is going to be replaced. A test counts
      them, and holds every other lesson to opening only circuits and tiles that are
      open to all. `design-counter` is the one new lesson for everybody: its circuit is
      open to all.
- [x] **An op-amp that is fed the wrong way round says so, and ends** (`doing.rs`,
      `inspector.rs`, `app.rs`, `symbols.rs`). Its panel says "Its supply is the wrong
      way round: the pin marked + is 30.0 V below the pin marked -. Swap what feeds the
      two. A real one does not survive that." The overview says it with no part
      selected. The two supply pins of the symbol carry a plus and a minus. And after
      half a second it burns out, as a real one does, and the line at the foot says
      why. (`an_op_amp_says_when_its_supply_is_wrong`,
      `an_op_amp_fed_the_wrong_way_round_says_so_and_burns`.)
- [x] **The sums of the textbook, held against the bench** (`byhand.rs`: eleven tests; the
      step `byhand` of `tools/check.ps1`, which is in the quick check too;
      `tools/byhand_ledger.py`; `docs/CALCULATIONS.md`). 483 sums in 299 small circuits.
      Each circuit is built of the parts of Kislap as they come off the palette and run
      in the simulator Kislap runs; each sum is worked by hand in the test, as on paper,
      and held against what is measured, within a tolerance that is written beside it
      with its reason. Steady currents: Ohm's law, resistors in series and side by side,
      the divider, Thévenin, two sources, the bridge, what a battery has inside, a knob,
      a meter that loads what it measures. Diodes, LEDs of all ten colours, zeners, the
      half-wave and the full-wave rectifier with their ripple, the bridge in one piece.
      Transistors: the switch, the PNP, fixed bias and the divider, the gain of a
      common-emitter stage with and without its bypass, the follower; MOSFETs as
      switches (2N7000, IRLZ44N, IRF520) and by the square law; a JFET by Shockley's
      equation. In time and in frequency: a capacitor and a coil that charge, capacitors
      in series and side by side, a circuit that rings, reactances, RC and RL filters
      with their phase, resonance and its sharpness, RMS of three shapes. A transformer
      from 220 V to 12 V, loaded and open. The 555 as a clock (two makes) and as a
      one-shot. The 7805, AMS1117, LM317T and 7905, and a whole supply from the wall. A
      comparator and a Schmitt trigger. And every one of the 29 types of op-amp in six
      sums (inverting, non-inverting, follower, how far its output swings, its gain a
      tenth of the way to where it ends, how fast its output turns), with an adder, a
      subtractor, an integrator and an amplifier that clips. Every sum that holds prints
      one line; the step fails when fewer than 450 are held, when one is not, or when
      the ledger is not what the run printed.
- [x] **An op-amp of a fast type stops where its sheet says** (`OPAMP_OVER` in
      `kislap-sim/src/device.rs`, the clamps in `sim.rs`;
      `a_fast_amplifier_stops_where_a_slow_one_does`). The check above found it: driven
      all the way, an op-amp went 30 mV past its swing for every volt a microsecond its
      type can turn. An LM741 was 15 mV out, a TL072 a quarter of a volt, an LM318 more
      than a volt, and an AD822 and an LMC6482 stood beyond their own supply. What holds
      the output at its swing is now as stiff as the current the type can give asks for.
- [x] **A regulator fed through next to nothing is solved** (`between_tries`, `reach` and
      `seeks` in `kislap-sim/src/sim.rs`). The curve of what a regulator takes has flat
      stretches, and the solver leapt from one to the other for ever: 12 V through
      100 kΩ gave a million steps with none of them settled, and taking the battery out
      of the circuit of the brushless motor at full throttle froze it and burnt the
      controller. The solver now closes in on the input of such a regulator between the
      two tries it has, by halves. (`a_regulator_fed_through_next_to_nothing_gives_nothing_and_is_solved`,
      `a_regulator_fed_through_a_resistor_follows_a_source_that_moves`, which holds the
      solver against plain halving; in the application
      `a_battery_taken_out_at_full_throttle_leaves_a_controller_that_is_off`, which fails
      without the mending with "the solver is stuck".)
- [x] **Another kind of a burnt part is a whole one** (`apply_set` in `app.rs`;
      `another_kind_of_a_burnt_part_is_a_whole_one`). Whoever put the board that suits
      the load where the wrong one had burnt had a burnt part under a new name. The same
      kind again does not mend it: for that there is "Replace with a new one".
- [x] **What a source stands goes with its size** (`thermal` in `doc.rs`;
      `a_large_source_stands_what_a_small_one_does_not`). Every battery lost its heat as
      a 9 V block does, so a pack of three lithium cells burnt at the 15 A it is made to
      give. How much a source may lose now goes with what it has inside: the pack gives
      the 40 A of its label and burns when it is shorted, and the block is done for at
      four watts, as it was.
- [x] **A board with a radio heads its program "Its sketch", and a lesson can put its
      light there** (`its-sketch` in `inspector.rs` and `tour.rs`). Two of the new
      lessons named the heading the panel of an Arduino has, and their light lay on the
      whole panel: the test that plays every lesson said so.
- [x] **What Kislap said is in what a script reads** (`dump` in `app.rs`: `toasts`), so a
      test or a tool can hold why a part burnt.
- [x] **The test that presses everything leaves the run as it found it** (`looks.rs`).
      Among what it presses is "Sign out", and who is signed in is one thing the whole
      program knows: run in one go with the test of the lessons, it left the 18 lessons
      of the club locked for it. It puts back who was signed in.
- [x] **182 steps spoken** (`tools/make_voice.py`), with 22 words more that are said as
      people say them (IRF520, D4184, ULN2003, 28BYJ-48, 7805, 78L05, GPIO, TRIAC, DIAC,
      the three ends of a relay's contact, the kV of a motor, a level below nought).

### How heavy it is

No circuit was added: the nineteen lessons begin with circuits that were there, 55 as
before, and the count of what each asks of the solver is as it was
(`no_example_asks_more_of_the_solver_than_it_did`). A regulator that is fed well is
solved as before; one that is starved takes up to 24 halvings in a step, where it took
steps without end. The 299 circuits of the new check run in a second and a half.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check: 536 tests, of which 532 were seen to
  pass and four are never run, each with its reason; the 483 sums of the textbook, each
  held; every lesson by itself and all of them in a row; 184 places with everything in
  them pressed (eight more than before); 2850 files with nonsense in them opened and
  run; 30 tests in a real window; a real browser; the script of the club; the Kislap
  that is handed out compiled without a warning, and a circuit built in it. All
  thirteen steps were well the first time, in 54 minutes.
- **Before that, the long tests one at a time**, and two of them found something. The
  test that plays every lesson found the light of two new lessons on the whole panel
  (`docs/LEARNED.md`, 113). And run in one go where the check runs them apart, the test
  that presses everything left the lessons of the club locked for the one after it
  (114).
- **The compiler's own second look** (clippy), on the tests too: 89 remarks of style,
  none of them a fault, and none of them new. Two that this version had added were
  mended: the card of a lesson took eight things, and a line of the new check set a
  value after the thing was made.
- **By eye**: the four pictures of the README, the amplifier of the comparison wired
  both ways, and a lesson at its sums and at its circuit.
- **What they do in the application**, read off its state. The amplifier of the
  comparison, wired right, shows 1.99 V going in and 3.98 V coming out. With its two
  supplies exchanged its panel says so at once, and half a second later it has burnt
  out with the line "U1 burnt out: Its supply was the wrong way round: the pin marked +
  stood 30.0 V below the pin marked -. Swap what feeds the two, then replace it." What
  is left then is three resistors: 499 mV at the output, which is 2 V × 10 000 / 40 050.
  The battery of the brushless motor taken out at full throttle leaves the time
  running, no step unsettled and nothing burnt. In the lesson on the dimmer for the
  mains the lamp has 218 V and 183 mA with the knob at nothing, 97 per cent of its
  light.
- **The voice, by a recogniser** (`tools/check_voice.py`, on the 19 new lessons): 181 of
  the 182 steps came back as their words. One, three clipped sentences in a row, came
  back as other words; it was written plainer and spoken again, and came back right.
- **The check on GitHub** for 0.1.15 (run 25) was well.
- **What nobody has heard** is as it was: the sounds of 0.1.14, the two voices of G8,
  and now the 182 new steps are his to listen to. This pass made no new sound.

### What these lines still leave open, said plainly

- **What the new check holds, and what it does not.** It holds the simulator against
  the sums of the book, with the parts of Kislap as their sheets give them. It does not
  hold Kislap against a real part on a real bench, and nothing here was measured with
  an instrument. Every part in these sums has the value that is printed on it: with
  "parts as they are bought" switched on, each is off by something within its
  tolerance, and no sum is held then; and none drifts with heat. The 299 circuits are
  small ones, each made for its sum; the 55 that come with Kislap have tests of their
  own.
  Where the sum of the book is itself rough, the tolerance is wide and says so: the
  ripple of a rectifier by the short formula comes out 9 to 14 per cent above what a
  capacitor really does, and a 555 with a small first resistor runs one per cent slower
  than 1.44 / ((RA + 2 RB) C), because its discharge leg keeps a tenth of a volt. Noise,
  distortion, what a chip's program does and the sums of the radio bench are not in
  it; the last have tests of their own.
- **Only the op-amp says that it is fed the wrong way round.** A comparator, a timer or
  a regulator that is fed so is as it was. And the half second after which the op-amp
  ends is by the clock of the window: with the circuit slowed a thousand times it burns
  before one whole wave is drawn.
- **The rest of L1**: 27 lessons, by name in `docs/LESSONS.md`. For the ESP32: a live
  page (WebSockets), boards on one Wi-Fi, board to board (ESP-NOW). For the parts of
  0.1.5: the comparator, the bridge rectifier, the transformer, the fuse, the JFET, the
  thyristor, a supply from the wall and a comparator that decides, part by part. For
  what moves: a motor and its figures, a motor on pulses with the diode beside it, a
  knob and a servo. For the radios: a wire by its name, four wires to a chip, LoRa from
  its registers to a line of text. And ten more modules to build.
- **A lesson of the club cannot be watched by somebody who is not signed in**, not even
  its first half at the board, which needs no circuit. It was the plainer rule, and it
  is his to change.
- **Nobody has listened to the 182 new steps.** A recogniser wrote them down and its
  words were held against theirs: one of the 182 came back with other words, a sentence
  too clipped to follow, which was written plainer and spoken again. How they sound is
  his to judge, with the two voices of G8.
- **The limits of 0.1.15 stand**: the air is one line over a flat earth, the bus is the
  hardware one, no battery runs down.
- **G8** waits for his answer, and **the installer and the website are still 0.1.0**, by
  his word.

### The next pass

0.1.17: the 27 lessons that are left of L1, and a thing to design for each part that
still has none.

## Version 0.1.15: a wire by its name, and radios on a bus (still the twelfth message)

He has said nothing new: this goes on from his "dont stop until you finish the still not
done section. and include those app lessons." It is the third part of what was still not
done: U2 (net labels), which the circuits of this part needed first, and A1 to A3 (the
four-wire bus on the chips, the nRF24L01+, LoRa), with two things to design that end in
the circuits. L1 follows in the version after this one. He has not said A, B or C for the
voice (G8): it is as it was.

### Done, each tried by a test

- [x] **A wire by its name** (U2: `PartKind::Label` in `doc.rs`, `netlist.rs`,
      `symbols.rs`, `inspector.rs`, `view3d/parts.rs`). A label names the wire it sits
      on, and every wire that carries the same name is one wire: what flows from one
      piece into another is counted, so the dots go on moving. A label whose name no
      other has is told of, with the name it was perhaps meant to have ("There is a
      supply: capital letters count"), and so is one that sits on nothing. Off its tile a
      label is called by its own designator, NET1, NET2, so that two new ones are not
      joined before they are named. It makes no dot where it sits on a wire, and on a
      pin it is as good as a wire to it. Its tile is beside Ground, its symbol is a flag
      with its name, which is read from below when it stands upright, and its panel has
      the name to type and a card, "One wire, drawn in pieces". On the board in 3D it is
      a pad with the name printed beside it. A script names one with `set NET1=name:SCK`.
- [x] **The four-wire bus on an Arduino** (A1: `SpiPeer` and `SpiSlot` in
      `kislap-avr/src/io.rs`). Until now nothing answered on it. What has
      its clock, its data-in and its data-out on pins 13, 11 and 12 of a board is found
      when the circuit is read, with whichever pins its select wire and the wire beside
      it are on. A byte the program writes goes to whatever is selected, whole, and the
      answer is in the register when the eight beats of the clock are over and not
      before. It hears its select wire at the moment the program moves it. It stays
      through a reset of the chip, and is told when the chip lets go of every wire.
- [x] **And on a board of the ESP32 family** (`World::spi` and `World::pin_wrote` in
      `kislap-esp/src/machine.rs`, `Wires` in `esplive.rs`): `SPI.begin(sck, miso, mosi)`
      on any pins, and a transfer goes to the radio that is on those three wires and
      is selected.
- [x] **A wire that only the radio hangs on stops nothing** (`net_pins` in `netlist.rs`,
      `quiet` in both chips). Every edge of a select wire was a moment at which the chip
      stopped for the circuit to be worked out, though nothing in the circuit feels that
      wire: a library asks its radio some thousands of times a second whether it is
      done. A pin with nothing on it but such a wire no longer stops the chip. The two
      ESP32 with their modems took 30 thousand steps of the solver a second, and take
      two thousand. And where there are radios, no chip runs past the moment the air
      next has something to give: a sketch that waits for an answer finds it when it
      has come.
- [x] **Three radios** (A2, A3: `Model::Radio` and `Radios` in `units.rs`,
      `kislap-esp/src/radios.rs`, `radiolive.rs`): the **nRF24L01+** on its small board
      with its antenna as a track; the same chip behind an RFX2401C, with an antenna
      that is screwed on (20 dBm out, read 10 dB fainter, 115 mA sending and 45 mA
      listening); and the **Ra-02**, the SX1278 of Semtech for 433 MHz with a spring for
      an antenna. To the solver each is what it takes from its supply in what it is
      doing, and the pin it asks with. Beside the solver it is the chip: its registers
      and what writing them does. More than its sheet allows at its supply ends it (the
      5 V of a board does), and a Ra-02 says so when a pin is driven above its supply.
- [x] **The nRF24L01+ as its sheet has it**: the registers of the library, three
      payloads waiting each way, six addresses to listen for, 126 channels, three
      speeds and four powers; packets that are numbered, checked and answered by
      themselves 130 µs after their last bit; an answer that carries something back;
      payloads that say their own length; sending again after a wait that is set, as
      often as is set, and giving up with a flag that has to be taken down; a packet it
      has twice is answered twice and kept once. It reads down to -94, -85 and -82 dBm
      at its three speeds, and takes 0.9 µA asleep, 26 µA standing by, 12.6 to 13.5 mA
      listening and 7 to 11.3 mA sending.
- [x] **The SX1278 in its LoRa mode**: spreading factors 6 to 12, ten bandwidths, four
      coding rates, the preamble, the sync word, a header or none, a check or none,
      chirps the other way up, and the setting for long symbols. How long a packet is
      in the air is the formula of Semtech's guide (ten bytes at 7 and 125 kHz: 41 ms;
      at 12: 991 ms). How weak a signal it reads is the noise in its bandwidth with 6 dB
      of its own, less what its spreading factor lets it read below that: 7.5 dB at 7,
      20 dB at 12. What it says of the strength and of the noise is what its registers
      would hold, and below the noise they hold the noise. Of its two outputs only the
      boosted one reaches the antenna of a Ra-02: a sketch that sends on the other is
      60 dB the weaker for it. As the other kind of modem (FSK) it keeps its registers
      and does nothing.
- [x] **An air between them** (`Air`, `Place`, `path_loss`): every radio of a circuit
      stands so many metres along one line ("Stands at"), in one of four kinds of
      place ("Where": open sky and in sight, near the ground, between houses, through
      walls). The way takes what empty space takes over the first metre, and then ten
      times an exponent for every tenfold of the distance: 2, 2.7, 3.5 or 4.5. A packet
      arrives whole at its end, as strong as that leaves it, or it is not read. Two
      that lie over each other in the same part of the band spoil each other unless
      one is 6 dB the stronger; chirps of two spreading factors leave each other alone.
      A radio that is carried somewhere else while the circuit runs goes on with what
      it was doing.
- [x] **The panel of a radio** (`radio_cards` in `unitpanel.rs`): the sum of its link
      with the figures it has now (what it sends, what it reads down to, what the first
      metre takes, how far another like it hears it), the packet and its answer or the
      spreading factor and its price, and what it takes. Its line says what it is
      doing, how many packets it sent, sent again, gave up and took, and what became of
      the last one that passed it: taken, answered, or why not, in words (another
      channel, another speed, another address, weaker than it can read, its buffer
      full, another signal over it, and a dozen more).
- [x] **Six sketches**, as the compiler made them: `nrf-send`, `nrf-receive`,
      `lora-send` and `lora-receive` for an Arduino, `esp-lora-send` and
      `esp-lora-receive` for the ESP32 family. They use the libraries NRFLite 3.1.2 and
      LoRa 0.8.0 as they are (MIT), which `tools/make_firmware.py` fetches and
      `assets/esp/libraries` carries. The library most people use for the nRF24L01+,
      RF24, is under the GPL and is not in Kislap; two sketches with it, compiled with
      the Arduino IDE, were run on the radio and did what they do on a real one (a
      helper among the tests, which is not run: it needs their two files).
- [x] **Two circuits** (`examples.rs`), each run by a test for what it is there for. "A
      knob here, a light there": two Arduino Nanos, each with an nRF24L01+ on a
      regulator of 3.3 V; the knob of the first is the brightness of the light of the
      second, every packet is answered, and with the second radio 60 m off each is sent
      sixteen times and given up until it is brought back to 30 m. "A reading from far
      away": two ESP32-C3 with a Ra-02 each; a line arrives at -102 dBm from three
      kilometres, not at all from thirty, and from thirty with both knobs at a
      spreading factor of 12, a second in the air and 12 dB under the noise. The light
      of the board that sends is lit for as long as a line is in the air, and its pin
      is the trace.
- [x] **Two things to design that end in a circuit** (`apply.rs`): a lamp that follows a
      knob thirty metres away (eight stages: a band that needs no licence, four wires to
      a chip, what is in a packet, an answer for every packet, what arrives thirty
      metres away, how much is to spare and how to have more, its supply, the finished
      link) and a tank in a field that is read three kilometres away (nine: why the
      radio of the board will not do, a chirp for every symbol, under the noise, what
      three kilometres take, which spreading factor, what slow costs, how long two cells
      last, the antenna and the wires, the finished link). 25 things to design in 137
      stages now, and 142 of the 683 sections of the three books put to use.
- [x] **A test in a real window** (`tests/e2e/radios.script`): a label is put down from
      its tile with the mouse, two of them join two pieces of a wire once they have one
      name, and a radio is carried off and back while its circuit runs.
- [x] **A click is a tap** (`esplive.rs`, `editor.rs`). A click of the mouse on a button
      of a board, or on a push button of the canvas, could be over before a sketch had
      looked at its pin once, when the computer was busy: the regular check found it
      (`docs/LEARNED.md`, 106). A button now stays down for a twentieth of a second of
      the circuit's time at the least, as under the quickest finger.

### How heavy the new circuits are

Counted, not timed (`no_example_asks_more_of_the_solver_than_it_did`): the two Arduino
boards with their radios ask 56 000 solvings of 26 unknowns for a second, which is 1.46
million, most of it because their scope is set to a thousandth of a second across a
square; the two ESP32 with their modems 4160 solvings of 23, which is 0.10 million. The
three heaviest are still the tone (7.6), the two bridges (4.0) and the motor on pulses
(3.3). What the count does not hold is the chips themselves: the first of the two
circuits runs two Arduino chips at once, each of which takes a fifth of a processor, and
is the first circuit that comes with Kislap to do so. It keeps up on the computer Kislap
is made on, with less room than the others have. The second costs next to nothing: a
sketch for the ESP32 that waits is passed over.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check: 517 tests, of which 513 were seen to
  pass and four are never run, each with its reason; every lesson by itself and all of
  them in a row; 176 places with everything in them pressed (six more than before);
  2850 files with nonsense in them opened and run; 30 tests in a real window; a real
  browser; the script of the club; the Kislap that is handed out compiled without a
  warning, and a circuit built in it.
- **The check was run twice, and the first run found a fault.** Eleven steps were well
  and one test in a real window was not: a click on BOOT in the panel of a board went
  down and came up within one picture, and the sketch, which looks at its pin every few
  milliseconds of its own time, never saw it. It happened while the computer was busy
  with other work, and it would happen to anybody on a slow day. A click is now a tap of
  a twentieth of a second at the least, on the buttons of a board and on a push button
  in a circuit (`docs/LEARNED.md`, 106). The second run was well in all twelve steps.
- **The compiler's own second look** (clippy), on the tests too: 89 remarks of style,
  none of them a fault, and none of them new.
- **By eye**: the names of the wires on the silk of the board in 3D; the Ra-02 with its
  spring and the nRF24L01+ with its amplifier as bodies; the two new pages of things to
  design; the panels of both radios, with where each stands and what arrives there.
- **What they do in the application**, read off its state: in the circuit of the
  nRF24L01+ 25 packets were sent and 25 taken, and at 60 m every packet that was given
  up had been sent again 15 times; at 30 m the signal arrives at −80 dBm; the radio
  takes 13.1 mA while it listens; at a spreading factor of 12 a line of ten letters is
  in the air for 991 ms; and at 30 km it arrives at −117 dBm, 12 dB under the noise.
- **What nobody has heard** is as it was: the sounds of 0.1.14 and the two voices of G8
  are his to listen to. This pass made no sound of its own.

### What these lines still leave open, said plainly

- **The rest of what was not done**: L1 (lessons with a voice for the club's parts and
  for the ESP32) with a thing to design for every part that has none. It is the next
  version.
- **The air is one line, over a flat earth.** Every radio stands somewhere along it, so
  three radios cannot stand in a triangle, and nothing is hidden behind anything. The
  way takes one exponent for all of its length: near the ground it is kind to a long
  link, where the ground really takes more the further it goes, and there is no
  horizon. Two modems at the height of a head are told they reach twenty kilometres;
  the curve of the earth is between them after ten. The panel of a radio says so when
  its sum comes out further than that, and the thing to design says what is not in the
  sum. A packet arrives whole or not at all: no bits are wrong, nothing fades from one
  moment to the next, a frequency is never a little off, and the noise is the same
  everywhere. The radio bench reckons a link in another way (empty space near by, the
  two rays further out, the horizon at the end); the air of a circuit does not use it,
  and the two give other figures for the same two radios.
- **The bus is the hardware one.** A radio is found on pins 13, 11 and 12 of an Arduino,
  and on the pins a sketch gives `SPI.begin` on an ESP32. A sketch that makes the bus
  itself, pin by pin, is not heard by it. Nothing else is on the bus yet: no card, no
  display, no memory. And the scope shows no clock and no data on its wires for the
  bytes a radio takes: sixteen edges a byte would be sixteen stops for nothing.
- **Of the nRF24L01+**: the carrier it can send without a packet, and the old packet
  without a number, were not tried with a library. An ESP32 has no sketch for it among
  those that come with Kislap, though the library is there.
- **Of the SX1278**: its other kind of modem (FSK and OOK) does nothing. Listening for
  one packet and giving up after a time is taken as listening on. Hopping between
  frequencies is not in. The library RadioHead was not tried. The Ra-02 is the only
  board: the RFM95W for 868 and 915 MHz has the same registers and no part number.
- **What a country allows is not checked.** A sketch can send at 20 dBm all the time on
  433 MHz, which few places allow; the second thing to design says what the rule is
  where it is one, and Kislap does not hold anybody to it.
- **No battery runs down**, still: how long two cells last a tank is a sum in the second
  thing to design, and is not seen.
- **These parts have no lesson of their own yet**: they list the lessons there are about
  the spectrum, the link, the noise and LoRa. Their own come with L1.
- **G8** waits for his answer, and **the installer and the website are still 0.1.0**, by
  his word.

### The next pass

0.1.16: L1 (lessons with a voice) and things to design for every part that has none.

## Version 0.1.14: what feeds a board, and a motor without brushes (still the twelfth message)

He has said nothing new: this goes on from his "dont stop until you finish the still not
done section. and include those app lessons." It is the second part of what was still
not done: M6 (the supply of a board) and M5 (brushless motors), each with a thing to
design that ends in the circuit. U2 with A1 to A3, and L1, follow in the two versions
after this one. He has not said A, B or C for the voice (G8): it is as it was.

### Done, each tried by a test

- [x] **A board has a supply, and can lose it** (`supply.rs`, `netlist.rs`, `live.rs`,
      `esplive.rs`). Until now a board had 5 V whatever was done to it. An Arduino Nano
      is now fed through its USB cable (5 V behind 0.2 Ω), which can be taken out; through
      its own regulator from the new pin VIN (an AMS1117-5.0: 1.1 V of headroom, 0.8 A,
      and its heat, which shuts it); or by whatever the circuit joins to its 5 V pin. It
      takes 15 mA for itself. Every pin that is joined to something is two resistors
      between that rail and ground, so what a pin gives is taken from the rail and is
      never more than the rail has; `analogRead` measures against the rail. Below 2.7 V
      the detector of the chip stops it, and 65 ms after the supply is back the program
      begins again. A board of the ESP32 family has the same: its plug on its 5 V pin,
      the regulator its board has (an ME6211C33 or an AMS1117-3.3) to its 3.3 V, what the
      chip takes with its radio off, listening and sending, and the detector of each chip
      (2.43, 2.44 or 2.51 V), after which it says "Brownout detector was triggered" and
      the lines of its loader, as the real one does.
- [x] **The card "Its supply"** in the panel of every board (`feedpanel.rs`): what feeds
      it, what its rail has, what the regulator passes, keeps and how warm it is, how
      often the supply fell and how far, and a tick for the USB cable. The cable is drawn
      on the schematic and on the board in 3D while it is in, and the light of the board
      goes out with its supply. A script takes the cable out with `set A1=cable:out`.
- [x] **Two circuits** (`examples.rs`). "A board that starts again": a Nano without its
      cable on a 9 V block, and a large servo on the 5 V of the board. The program begins
      again six times a second and the horn gets nowhere; a click on SW1 gives the servo
      four cells of its own, and it goes from end to end. "ESP32: a radio on a coin
      cell": the chip runs, its radio pulls the cell down, and the chip says why it
      starts again; on two AA cells it joins. A test runs each as it is found and as it
      is cured.
- [x] **A fault of the chip of an Arduino, found by that circuit**: `Serial.flush()`
      never came back (`docs/LEARNED.md`, 84). Mended in `kislap-avr`, with a test. And
      a servo once it runs goes on down to a volt (87).
- [x] **A brushless motor** (`units.rs`, `Model::Brushless`; `Brushless` in
      `unitlive.rs`): the A2212 wound for 1000, 1400 and 2200 turns a minute for each
      volt, with a propeller to choose (none, 6 × 4, 8 × 4.5, 10 × 4.5). To the solver it
      is what a battery and a controller see of it on average over a turn: a motor with
      brushes whose resistance grows with its speed, its shaft a capacitor, and the air
      on its propeller, which takes the square of the speed. With nothing on it, it makes
      9850 turns a minute on 10 V and takes 0.50 A; with its 10 × 4.5 on three lithium
      cells 6880 turns, 15.2 A and 873 g; with a propeller of 10 × 5 it is within 2.5 % of
      the one loaded line of its sheet. A propeller too large asks 56 A of the one for
      2200 kV, and it says so and burns. On a battery alone it is a short circuit, and
      says so.
- [x] **A speed controller** (`Model::Esc`; `Esc` in `unitlive.rs`): 30 A, two or three
      lithium cells, and a regulator of 5 V and 2 A for the board. It measures the pulses
      on its signal wire as a servo does; wakes in a second and counts its cells; does
      nothing until it has had half a second of zero throttle; gives the motor as much
      of the battery as the pulse asks for, and takes from the battery that share of the
      motor's current; takes its power back when the battery falls below 3.15 V a cell,
      and gives it again after zero; lets the motor go after a second without pulses,
      and does not brake it. What the battery gives is, to a hundredth, what the two
      parts turn into heat and what the propeller does to the air: a test holds that.
- [x] **They find each other by their wires** (`netlist.rs`, `Mate`): a motor whose three
      wires are on the three outputs of a controller is driven by it. With its wires in
      their order, or moved on by one or two, it turns one way; with any two changed
      over, the other. With one wire short it does not turn, and both parts say which.
- [x] **The circuit "A propeller and its throttle"** and the sketch `esc-throttle` (three
      seconds of zero, then a knob on A0 is the throttle). The board has no cable: it
      runs on the 5 V of the controller. Two kinds of lithium pack are among the sources
      (eighteen now). A test runs it: armed after its three seconds, 3250 turns a minute
      with the knob at 35 hundredths, 6880 and 15 A with the knob all the way up, and
      the board notices nothing of it.
- [x] **Seen and heard**: the motor on the schematic with its propeller, which is a disc
      when it is too fast to follow; in 3D on its foot with its bell, blades with orange
      tips, and a disc one sees through; the controller in its yellow sleeve with a bar
      that fills with the throttle. The controller beeps through the motor as a real one
      does (three notes, a beep for each cell, a long one when it is armed), and the
      propeller is heard, higher the faster it turns.
- [x] **Two things to design that end in a circuit** (`apply.rs`): a servo arm that does
      not reset its board (eight stages: the fault read first, what feeds the board,
      what a servo takes as it starts, where the two meet, what a capacitor can carry,
      what a battery has inside, one ground and two supplies, the finished supply) and
      four propellers for a drone of 1.2 kg (eight: what each must lift, what a propeller
      asks for, kV, where motor and propeller meet, the controller, the battery, the
      heat, the finished arm on the bench). 23 things to design in 120 stages now, and
      127 of the 683 sections of the three books put to use.

### How heavy the new circuits are

Counted, not timed (`no_example_asks_more_of_the_solver_than_it_did`): the brushless
motor asks 33 100 solvings of 19 unknowns for a second, which is 0.63 million; the board
that starts again 0.17 million; the coin cell 0.03 million. The three heaviest are still
the tone (7.6), the two bridges (4.0) and the motor on pulses (3.3). One circuit that was
there is heavier for this pass: the ESP32 that draws a sine went from 0.40 to 1.69
million, because the regulator of its board is in the circuit now, and a regulator is
solved by trying (three solvings for a step where there was one). It keeps up.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check: 494 tests, of which 491 were seen to
  pass and three are never run, each with its reason; every lesson by itself and all of
  them in a row; 170 places with everything in them pressed (five more than before);
  2745 files with nonsense in them opened and run; 29 tests in a real window; a real
  browser; the script of the club; the Kislap that is handed out compiled without a
  warning, and a circuit built in it. All twelve steps were well the first time they
  were run. The counts that a test in a real window keeps, of the tiles and the circuits
  a member has (90 and 53 now), were changed with the parts this time: the pass before
  forgot them, and its check had to find that out.
- **The compiler's own second look** (clippy), on the tests too: 89 remarks of style,
  none of them a fault, ten fewer than before. Four are in what this pass wrote: a
  conversion that is not needed, two types that are long to read, and one in the rig of
  a test.
- **By eye**: the circuit of the brushless motor in its window, with the motor and then
  the controller selected, running; the drawing of the three windings on the card of
  the motor; the same circuit in 3D at rest, where the two blades are seen, and running,
  where they are a disc that is seen through; the card of the supply of a board while
  that board starts again and again.
- **What they do in the application**, read off its state: with the knob at 35 % the
  controller has counted three cells, hears pulses of 1349 µs and drives; the motor
  carries 3.56 A and turns 3250 times a minute; the battery gives 1.29 A at 11.06 V;
  and the board, whose cable is out, runs on 5.0 V from the regulator of the controller.
- **What nobody has heard.** The three notes and the beeps of the controller and the hum
  of the propeller are made as numbers, and their tests count what is made. No ear has
  listened to them: they are his to listen to, as the two voices of G8 are.

### What these lines still leave open, said plainly

- **The rest of what was not done**, in the order it will be taken: U2 (net labels)
  with A1 to A3 (the four-wire bus on the chips, nRF24L01+, LoRa), then L1 (lessons with
  a voice for the club's parts and for the ESP32) with more things to design.
- **What feeds a board is not all of a real one.** The diode after the plug is not in:
  a board on its cable has 5.0 V on its 5 V pin, where a real one has about 4.7 V. A pin
  that is held above the rail does not feed the board. The radio of an ESP32 takes its
  current steadily, where a real one takes it in bursts. More than a chip stands on
  its rail is said, and ends nothing. And no battery runs down: how long one lasts is
  a sum in the two new things to design, and is not seen.
- **The three wires of a brushless motor carry their average**: the same voltage on all
  three, and no current. What they really carry is said in words, in figures and in a
  small picture on the card of the motor; the scope does not show it. The solver would
  have to take some thirty thousand steps a second for it, for one motor.
- **One controller, one size of motor, one arm.** There is no drone that flies, and no
  program that holds one level. The controller has nothing to set, no brake, and does
  not learn the range of a throttle. The propeller is always in still air.
- **Kislap's brushless motor wastes a few hundredths more than the real one** when much
  is asked of it (`docs/RESEARCH.md`, 12.3), and it starts whenever it is given
  anything, where a real one may stutter.
- **These parts have no lesson of their own yet**, as those of 0.1.13: they list the
  lessons there are. Their own come with L1.
- **G8** waits for his answer, and **the installer and the website are still 0.1.0**, by
  his word.

### The next pass, in the order it will be taken

0.1.15: U2 (net labels) and A1 to A3 (the four-wire bus on the chips, nRF24L01+, LoRa).
0.1.16: L1 (lessons with a voice) and things to design for every part that has none.

## Version 0.1.13: what switches and what steps (the twelfth message, of 10 December 2026)

What he asked, in his words, when 0.1.12 was told to him: "dont stop until you finish the
still not done section. and include those app lessons. specially the application types
which tackles an application problem where it introduces concepts and solving along the
way until you finally build the finish one." What was still not done stood at the foot of
0.1.12. This is the first part of it: M4 (steppers, with the ULN2003) and the relay and
MOSFET modules of M2, each with a thing to design that ends in the circuit. The rest
follows in the versions after this one, in the order at the foot of this section. He did
not say A, B or C for the voice (G8): it is as it was.

### Done, each tried by a test

- [x] **Relays on their boards** (`units.rs`, `Model::RelayBoard`): the KY-019 and the
      one with an optocoupler. To the solver each is the relay there was, a transistor,
      the diode across the coil, a light and their resistors, and for the second an
      optocoupler: what a pin gives (4.3 mA from 5 V, 2.6 mA from 3.3 V; 1.9 mA taken in
      by the pin that holds IN low), what the board takes (74 mA), and that a supply of
      3.3 V does not pull the coil in, come out of those. The armature is looked after as
      a relay's is. A test holds all of it, for a pin of 5 V, of 3.3 V, low, and joined to
      nothing.
- [x] **MOSFETs on their boards** (`Model::FetBoard`, `Fets`): the IRF520 and two
      AOD4184A. With 10 V at its gate the IRF520 keeps 0.28 V of an ampere; with the 5 V
      of a pin it keeps a volt and a half and says "Half open", with what to take in its
      place; with 3.3 V it passes 24 mA. The D4184 keeps a few thousandths of a volt from
      3.3 V. Given pulses, each tells how much of the time it is on and how often, and
      what it passed while it was on.
- [x] **The ULN2003A, and its board** (`Model::Sinks`): seven switches to ground, four on
      the board with a light for each. A switch keeps 0.86 V at 100 mA; an input takes
      what 2.7 kΩ and two junctions take; with COM on the supply the kick of a coil rises
      a diode above it, and with COM open it leaps past 25 V. To the solver a switch is a
      switch, thrown beside it (`docs/LEARNED.md`, 79).
- [x] **The 28BYJ-48** (`Model::Stepper`, and `Stepper` in `unitlive.rs`): four coils in
      the solver, and beside it the rotor: the coils that carry current pull it towards a
      place, and it follows as its weight, what rubs, what its own coils do to it and
      what is on its shaft let it. 204 steps at a hundred a second are 204 steps, there
      and back to where it began; 512 a second it follows; 1024 a second from rest it does
      not, and says "It cannot follow"; with four tenths of what it holds on its shaft it
      follows a hundred a second and not 512; held by a hand it stays; with its pins in
      the wrong order it goes nowhere. `docs/RESEARCH.md`, 11.4, says what of it is from
      its sheet and what was fitted, and to what.
- [x] **Three circuits** (`examples.rs`): "A board and a relay" (the sketch `button`
      clicks a KY-019, which lights a lamp on four cells of its own), "A MOSFET and a
      lamp" (the sketch `fade`, an IRF520 board and a 12 V lamp), "A stepper, step by
      step" (the new sketch `stepper`: a turn, a rest with all coils off, the turn back).
      A test runs each for what it is there for (`docs/LEARNED.md`, 78).
- [x] **Three things to design that end in a circuit** (`apply.rs`): a lamp switched from
      a board (six stages: two circuits that must not touch, the coil, the transistor,
      the kick, the optocoupler, the finished switch), a strip of lights dimmed (five:
      the share of the time, the gate, the sheet read at 5 V, the heat, the finished
      dimmer), a blind that opens half way (six: counting steps, the order of the coils,
      what switches a coil, the pace, the torque, the finished blind). 21 things to
      design in 104 stages now, and 121 of the 683 sections of the three books put to use.
- [x] **The sketch `stepper`** is compiled with Arduino's own Stepper library, which the
      Arduino IDE 2 does not come with: `tools/make_firmware.py` fetches it into
      `tools/arduino-libraries` (not kept in git) and points the compiler there, so that
      nothing is installed into anybody's own Arduino folder. The chip's table is held to
      this program too: fifteen now, and a test says so when a sixteenth is added and
      not listed.

### How heavy the new circuits are

Counted, not timed (`no_example_asks_more_of_the_solver_than_it_did`): the stepper asks
92 740 solvings of 32 unknowns for a second, which is 3.0 million; the MOSFET and its
lamp 1.4 million; the relay 0.12 million. The three heaviest are still the tone (7.6),
the two bridges (4.4) and the motor on pulses (3.3). In a window, with the computer in
use, the stepper made 4.02 s of its own time in 4 s of the watch.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check: 471 tests, of which 468 were seen to
  pass and three are never run, each with its reason; every lesson by itself and all of
  them in a row; 165 places with everything in them pressed (eight more than before:
  the new circuits and what their parts bring up); 2576 files with nonsense in them
  opened and run; 29 tests in a real window; a real browser; the script of the club; the
  Kislap that is handed out compiled without a warning, and a circuit built in it. All
  twelve steps are well. One of them was not at first: a test in a real window counts
  the tiles and the circuits a member has, and still said 83 and 47 where there are 88
  and 50. The count was put right and that step run again, with the one that looks for
  every test in what was printed.
- **The compiler's own second look** (clippy), on the tests too: 99 remarks of style, none
  of them a fault. Four are in what this pass wrote: two of the same kind in the cards
  of the panel, two in its tests.
- **By eye**: each of the three circuits in its window, with its part selected, running;
  the relay after a press of the button; each new symbol close up (the first drawing of
  the MOSFET board was a tangle and was made again; the name on the board of the stepper
  lay on the mark of its minus and was moved); the three in 3D.
- **What they do in the application**, read off its state: the relay board takes 4.16 mA
  at S and 73.7 mA from the 5 V pin, and 0.30 A pass its contact to the lamp; the MOSFET
  is on 60 % of the time, 490 times a second, passes 0.46 A and keeps 0.55 V; the
  stepper is at half a turn after two and a half seconds and at 0.80 of a turn after
  seven, which is a whole turn, a second of rest and a fifth of the way back.

### What these lines still leave open, said plainly

- **The rest of what was not done**, in the order it will be taken: M6 (the supply of a
  board) with M5 (brushless motors), then U2 (net labels) with A1 to A3 (the four-wire
  bus, nRF24L01+, LoRa), then L1 (lessons with a voice for the club's parts and for the
  ESP32) with more things to design. None of those is begun.
- **These seven parts have no lesson of their own yet.** Each lists the lessons there
  are about what it is made of. Their own come with L1: the voice takes hours.
- **The stepper's figures that no sheet gives are fitted** (`docs/RESEARCH.md`, 11.4),
  and what it generates as it turns is not in its coils.
- **One relay to a board, one stepper**: the boards of two, four and eight relays, the
  A4988 with a NEMA 17, and the solid-state relay are not in.
- **G8** waits for his answer, and **the installer and the website are still 0.1.0**, by
  his word.

### The next pass, in the order it will be taken

0.1.14: M6 (a board fed from a battery, its regulator, what it takes itself, the
brown-out that starts it again) and M5 (a brushless motor and what controls it). 0.1.15:
U2 (net labels) and A1 to A3 (the four-wire bus on the chips, nRF24L01+, LoRa). 0.1.16:
L1 (lessons with a voice) and things to design for every part that has none.

## Version 0.1.12: what a fault costs, and a chip that runs faster (the eleventh message; finished on 10 December 2026)

What he asked, in his words: "finish what we are still missing. and always do the full bug
check. since we are still waiting for the certification, we still have time to finish this
before updatating it wth the real one." What was still missing stood under 0.1.11: two
things of that pass (a mark that tells of a start that failed, a copy of the circuit kept
against a fault), the second half of C3, and the pass that was planned before it. The first
three are in. G8 was measured and waits for his ears. The rest of the pass is as it was, and
is said so below, in the order it will be taken.

### Done, each tried by a test

- [x] **A circuit that is not saved is kept against a fault** (`kept.rs`, `app.rs`). While
      the circuit that is open has changes that are not saved, a copy of it is written
      beside the settings every quarter of a minute, as the file it would be saved as
      (`%APPDATA%\Kislap\kept-NUMBER.kislap`, NUMBER being the number Windows gives the
      running program, so that two Kislaps side by side do not take each other's). It is
      written beside its place first and moved there whole, so that a fault in the middle
      of the writing leaves the copy before it and not half a file; and it is written
      again only when the circuit has changed since. Saving takes it away, and so do
      opening another circuit in its place and leaving Kislap in the ordinary way. One that
      is still there at the next start, of a Kislap that no longer runs, is opened again
      where nothing else was asked for: on the bench and not behind the home page, marked
      as not saved, without the name of a file, and with the words "Kislap closed without
      warning last time. This is your circuit as it was then: save it to keep it." What
      cannot be read is thrown away; a circuit of the club's, where nobody is signed in,
      waits until somebody is. Five tests hold the files, three hold the application
      without a window (`looks.rs`), and one works a real window: a Kislap is given a
      change, is stopped from outside as the task manager stops a program, and the next
      start has the circuit again, once (`tests/e2e.rs`).
- [x] **A start that dies sets the graphics card aside** (`kept.rs`, `main.rs`). A fault
      inside a graphics driver takes the whole program with it, and nothing can be said.
      So a mark is written before the window is asked for (`starting-NUMBER.txt`, with the
      time), and taken away when five frames have been shown. It is also taken away where
      what went wrong is told: when the window could not be opened (Kislap then starts
      itself once more without the card, as since 0.1.11), at a fault of the program that
      is told in a window, and when Kislap is left. A mark that the next start finds, of a
      Kislap that no longer runs or that has been starting for more than two minutes, is a
      start that died without a word. From then on Kislap draws by the processor: the note
      `no-card.txt` says when and why, the bar at the foot says "drawn without the graphics
      card" with the reason, and the File menu has "Try the graphics card again", which
      takes the note away for the next start. A second Kislap that is started while the
      first is still starting is not taken for a death. The files are held by tests, the
      line of the menu is pressed by one (`looks.rs`), and one starts a real window four
      times: as it is, with the mark of a start that died put beside it (it draws with the
      Microsoft Basic Render Driver and writes the note), once more (it stays so), and
      with the note taken away (the card is back).
- [x] **The second half of C3: a program is read once** (`kislap-avr`, `lib.rs`). The chip
      of an Arduino, and the ATtiny85, which shares its core, took every instruction
      apart each time they came to it. Now each place
      of a program is read the first time it is run, into a table of what it is (some
      fifty kinds), the one or two registers it names and its number; after that an
      instruction is one look into the table and a few lines. The instructions that are
      rare (multiplying, a byte of the program itself, a bit of a port, the flags, sleep)
      are still read word by word, by the code there was, which stays as the yardstick. A
      word that is written anew (a new program, an erasure, a programmer) is read anew,
      and so is the one before it, which may be an instruction of two words. Held by four
      tests: each of the fourteen programs that come with Kislap run on two chips, one by
      the table and one word by word, 600 000 instructions each, with everything the chip
      has compared after every single instruction; each of them for half a second in the
      pieces the application runs it in, interrupts and timers and all; six thousand
      programs of words no compiler wrote; and a word changed under the table.
- [x] **Sixty files with nonsense of every circuit, at every check** (`tools\check.ps1`,
      the step `files`). The eleven thousand of 0.1.11 were opened once, by hand. The
      test that opens four of each circuit can now be told how many, and the check tells
      it sixty: 2820 files, of which the reader refuses 406 and 2414 are opened, drawn
      with the panels of their parts, and run. Two minutes.
- [x] **`--keep-in FOLDER`** (`main.rs`): the mark and the copy are kept in that folder,
      in a run a script works too, which otherwise leaves nothing behind. It is what lets
      the two tests above stop a Kislap half-way and see what the next one makes of it.

### How much faster the chip is, and under what that was taken

`what_an_instruction_costs` (`kislap-avr`, a measure and not a test) runs the same work
through the table and word by word, turn about, flat out. It was run twice, both times
with other programs in use on the computer (an i5-8250U).

| | first run | second run |
|---|---|---|
| A loop of five instructions, word by word | 22.6 ns an instruction | 22.1 ns |
| The same, by the table | 16.9 ns | 16.6 ns |
| Blink | 1.25 times as fast | 1.33 |
| Fade | 1.44 | 1.34 |
| OLED | 1.51 | 1.50 |
| Voltmeter | 1.32 | 1.39 |
| Two motors | 1.77 | 1.34 |
| Servo sweep | 1.45 | 1.33 |

The loop came out the same both times: a third faster. The programs did not: the 1.77 of
the first run is a laptop that changed its speed between the two halves of a pair, and is
not a figure. What can be said is **about a third faster, and half as fast again where a
display is written to**. By the table a chip runs 4.8 to 6.1 times as fast as a real one
on this computer, where it ran 3.6 to 4.1 times. What a running circuit takes of a
processor in all (43 % under 0.1.11) was not read again: the computer was in use, and a
light load cannot be timed on it then.

Under 0.1.10 it was written that taking an instruction apart "is most of what it costs
now". It was a quarter: 5.5 of 22 ns. What is left is the instruction itself and what is
kept around it, the time and the interrupts.

### G8, the voice made smaller: measured, and waiting for an ear

The voice is 140 MB of the 162 MB of the program: 1373 recordings, kept as four bits a
sample at 24 kHz (IMA ADPCM, 96 kbit a second). The recordings they were made from are
still there (`target/voice/wav`: whoever clears `target` keeps that folder, or the voice
has to be spoken again, which takes hours). So another way of keeping them was tried, Ogg
Vorbis at four settings:

| | size, of what it is now | how far its spectrum is from the recording's |
|---|---|---|
| As it is (ADPCM) | 1 | 7.3 dB |
| Vorbis, quality 0 | 0.35 | 22 dB |
| quality 1 | 0.40 | 14 dB |
| quality 2 | 0.46 | 11 dB |
| quality 3 | 0.52 | 9 dB |

And the signal stands 25.7 dB over what differs from the recording as it is kept now,
and 13 to 17 dB as Vorbis. Smaller by half and more, and by both measures further from
the recording than what there is. Neither measure says what an ear hears: Vorbis throws
away what it takes to be inaudible, which is exactly what such measures count. So nothing
was changed. Three sentences, each three ways (as now, 40 per cent of the size, half),
are in `dist/voice-trial`, with a note of what to listen for: B would make the download
about 65 MB where it is 135, C about 80 MB. It is his to say A, B or C. A reader for
Vorbis would have to come into the program with it.

### The bug check: what was looked at, and how

- **Every test there is**, by the regular check, which has twelve steps now: 461 tests,
  of which 458 were seen to pass and three are never run, each with its reason; every
  lesson by itself and all of them in a row; 157 places with everything in them pressed;
  2414 files with nonsense in them opened and run; 29 tests in a real window; a real
  browser; the script of the club; the Kislap that is handed out compiled without a
  warning, and a circuit built in it. 43 minutes, and all is well.
- **The compiler's own second look** (clippy), on the tests too this time: some ninety
  remarks of style, none of them a fault, and none in what this pass wrote. One of them
  stops the look at the tests: 0.693147 written out in the test of the 555, where the
  language has the logarithm of two by name. It has it by name now.
- **The change of the pass, read from the top once more** before it was checked: one
  line too many (`docs/LEARNED.md`, 77).
- **The Kislap that is handed out, from outside**, as Windows sees it: it holds 186 MB
  with a circuit on the screen, 240 MB in the 3D view and 184 MB on the radio bench, as
  0.1.11 did; fifteen threads, and a sixteenth of Windows' own that comes and goes. Three
  circuits (an Arduino that blinks, the tone, the display) ran three minutes each, and
  each held at the end what it held at the start.
- **The two new things, in the Kislap that is handed out**, as the tests do them in the
  build of the tests. Stopped from outside sixteen seconds after a change, it had the
  circuit again at the next start, marked as not saved, and left nothing beside the
  settings when it was closed. With the mark of a start that died beside it, it drew with
  the Microsoft Basic Render Driver and wrote its note; with the note gone, the card was
  back.
- **By eye**: sixteen pictures of the Kislap that is handed out, as somebody sees it who
  is not signed in: a circuit, the same in 3D and as a thermal picture, the File and the
  Examples menus, the home page, the page of the club, the About window, an Arduino that
  blinks, the tone, a display that the chip writes to through the table, the frequency
  response, the radio bench with its chart and in 3D, a step of a lesson, and a practice
  problem; and the two pictures of the README. Nothing was found in them.
- **What a running circuit takes**, read once in passing, with the computer in use: 36 %
  of a processor for the Arduino that blinks, of which the thread of the circuit takes
  6.6. Under 0.1.11, on the idle computer, it was 43 and about 9. The two were not taken
  alike: it is where to look the next time the computer is idle, and not a gain that is
  claimed.

### What these lines still leave open, said plainly

- **The pass that was planned is as it was**, less its C3: M6 (the supply of a board),
  M4 (steppers, with the ULN2003), the relay and MOSFET modules, L1 (lessons for the
  club's parts and for the ESP32), U2 (net labels), M5 (brushless motors), A1 to A3 (the
  four-wire bus, nRF24L01+, LoRa). Each is a version's work of the size of 0.1.8 or
  0.1.9. None of them was begun.
- **G8** waits for his answer.
- **A start that really dies was not seen.** The mark was put there by a test, and by
  hand a build was made to leave before its window. No driver was made to break.
- **The copy is a quarter of a minute old at the most**, not the circuit to the last
  click; and what a board was doing (its program half-way, the charge of a capacitor) is
  not kept, only the circuit.
- **A circuit that runs** takes what it took of a processor, less what the chip gained:
  not read again (above).
- **The PICs** read every instruction as before. The table is in the core that the
  ATmega328P and the ATtiny85 share, so both have it, and three of the fourteen programs
  it is held to are the ATtiny85's. What it gains was timed on the ATmega328P only.
- **The installer and the website are still 0.1.0**, by his word, and `target` still
  holds 32 GB that are his to clear.

### The next pass, in the order it will be taken

M6 (the supply of a board: what its regulator gives, a motor on the battery of the chip,
the brown-out), M4 (steppers, with the ULN2003 of M2), the relay and MOSFET modules of M2,
L1 (the lessons for the club's parts and for the ESP32), U2 (net labels), G8 when he has
said which, M5 (brushless motors and what controls them), then A1 to A3 (the four-wire
bus, nRF24L01+, LoRa).

## Version 0.1.11: a scan for faults, what Kislap takes of a computer, and the folders (the tenth message, of 9 December 2026)

What he asked, in his words: "make a full bug scan on all the functionality, the visuals,
and the UI overall. then optimize the app. since we are using Rust, we can make this thing
better than before. then sort the folders. and it should have a section for updating the
app on the ms store". Nothing new to see was asked for, and nothing new to see was made.
What changed is what Kislap takes of the computer it runs on, what it says when something
goes wrong, and where things are.

### The scan: what was looked at, and how

- **Every test there is**, by the regular check (`tools\check.ps1`), before and after.
- **The compiler's own second look** (clippy, for what is wrong, suspicious or slow):
  seven remarks, none of them a fault.
- **Files with nonsense in them.** 11 242 files were made of the 47 circuits that come
  with Kislap, each with one thing changed: a number made nought, or less, or beyond all
  measure, a name that names nothing, a switch the other way. Each was opened, drawn with
  the panels of its parts, and let run. None broke Kislap, none broke the thread its
  circuit runs on, none hung. A test now does 188 of them every time, the same ones.
- **Every circuit for a good while**: 2000 divisions of its scope, six seconds at the
  most. No error, no step the solver gave up, no voltage that no circuit has. A test now
  runs each for 1000 divisions, to the same count of steps on every computer.
- **By eye**: a picture of each of the 47 circuits, twelve of them in 3D and as a thermal
  picture, the home page, the page of the club, the About window, the four menus, the
  pages of lessons and of applications, the radio bench with its chart and in 3D, a
  practice problem before and after its answer, a lesson, the opening and the closing,
  the frequency response, and the panels of four kinds of part: some hundred pictures,
  looked at as sheets and one by one where something caught the eye.
- **The program from outside**, as Windows sees it: what it holds of memory, its threads
  and what each takes of the processor, the libraries it has loaded, how long it takes to
  start, and whether what it holds grows in three minutes of running (it does not: 185 MB
  at the start and at the end, for an Arduino, a tone from two transistors and an ESP32).

### Found, and mended, each tried by a test or by hand as it says

- [x] **Three quarters of a gigabyte for a drawing of a circuit** (`main.rs`). Kislap held
      792 MB of memory with a small circuit on the screen, and 1075 MB in the 3D view. The
      library that speaks to the graphics card asks for memory 256 MB at a time unless it
      is told that less will do. Told so, Kislap holds 184 MB, and 240 MB in the 3D view;
      a frame takes as long as it did. Read off the process, both builds one after the
      other on the same idle computer.
- [x] **A window that is put away was drawn sixty times a second** (`app.rs`). Minimised,
      with a circuit running, Kislap's drawing took 20 % of a processor for frames nobody
      sees. It is now worked ten times a second while it is put away: 3 %. The circuit
      runs on as before, and so does what is heard: while a buzzer sounds or a lesson
      plays, nothing is slowed. A test holds the pace and the two exceptions.
- [x] **Two drivers were loaded and never used** (`main.rs`). Kislap asked for every way
      to the graphics card there is (Direct3D 12, Vulkan, OpenGL) and then took Direct3D
      12, as it always does where a real card has it. The other two were loaded all the
      same, with their threads. Direct3D 12 is now asked for alone where a real card has
      it, which is asked of Direct3D first; a computer whose card has none keeps all three,
      as before. Kislap has 15 threads where it had 20. In an earlier look, with other
      programs open, a thread of Intel's OpenGL driver was seen to take 8 to 15 % of a
      processor while Kislap was held; on the idle computer it was 0.6 %, and holding now
      takes 1.4 % where it took 2.2. Starting takes what it took (0.85 s to the first
      frame and out again, against 0.86 to 0.96).
- [x] **Kislap closed without a word** (`mishap.rs`, `main.rs`). There is no console
      behind its window. If its window could not be opened it was simply not there, and a
      fault in the program closed it with nothing said. Now: when the graphics card will
      not start, Kislap starts itself once more and draws with the processor
      (`--safe-graphics`), and the bar at its foot says "drawn without the graphics card",
      with why and what may mend it; when that fails too, a window of Windows says what the
      graphics said. A fault on the thread that draws is told in such a window, and a note
      of four lines is kept at `%APPDATA%\Kislap\last-fault.txt`: the version, the line of
      the program, what the fault said, the graphics card. It is sent nowhere, and
      `docs/PRIVACY.md` lists it. Tried by hand with a card that was made to fail and a
      fault that was made on purpose; what the notes and the windows say is tested.
- [x] **A circuit that broke the thread it runs on stood still for good** (`app.rs`,
      `live.rs`), with its steps a second still on the bar. Nothing was found that does
      that. If something ever does, another thread takes its place and has the circuit
      again, and it is said. A circuit that breaks that one too, at once, is left stopped
      until it is changed or started by hand. A test breaks the thread on purpose, twice.
- [x] **The frequency response stayed over the next circuit** (`response.rs`). Its window
      did not go when another circuit was opened or a lesson began, and showed the plot of
      the circuit before over the new one; and Esc, which puts every other window away,
      did nothing to it. Both are mended, and the window names the key. Found by eye.
- [x] **"plays through ...ng: Windows has no speakers to give"** (`shell.rs`). On a
      computer without speakers the line of the File menu was cut at its front, as a path
      is, and the name of a pair of headphones lost its beginning in the same way. It
      keeps its beginning now. Found by eye.
- [x] **A step of the check read the names of the files, not the files**
      (`tools\check.ps1`). The search for a long dash was handed a list of names as words,
      and found nothing in anything, whatever was written. It reads 329 files by their
      paths now, says how many, and tries itself on a file that has one. Nothing had
      slipped through: the only long dashes kept are eleven in `docs/books`, where the
      three books name their own chapters.
- [x] **The voice was written out wherever it was named** (`voice_clips.rs`). The table of
      the recordings, 140 MB, was a `const`, which the compiler copies to every place that
      names it. The program of the tests held it twice and was 313 MB; it is 173 MB. What
      the compiler keeps to build fast came to 80 GB in three days of work. It is a
      `static` now, and `tools\tidy.ps1` frees what building leaves.

### What it takes of the computer now

Both builds, one after the other, on the computer Kislap is made on (an i5-8250U with an
MX110), **doing nothing else**, each for ten seconds after eight to settle. The share of a
processor is of one of its eight; no two runs are alike to better than a tenth of it.

| | 0.1.10 | 0.1.11 |
|---|---|---|
| Memory held, a circuit on the screen | 792 MB | 184 MB |
| Memory held, the 3D view | 1075 MB | 240 MB |
| Memory held, the radio bench | 791 MB | 184 MB |
| A circuit runs (an Arduino that blinks): all of Kislap | 42 % | 43 % |
| The same, put away (minimised): all of Kislap | 29 % | 12 % |
| The same, put away: the thread that draws | 20 % | 3 % |
| Held, nothing moving but Kisla | 2.2 % | 1.4 % |
| Threads | 20 | 15 |
| The program | 169.1 MB | 162.3 MB |

### Made faster, and what was measured and thrown out

- [x] **What is handed out is built as one piece** (`Cargo.toml`, the profile `ship`).
      The profile the tests use builds each crate in sixteen pieces and keeps what it needs
      to build fast after a small change. Built as one piece and with nothing kept, a
      frame of the application costs the processor about 7 % less to lay out and to cut
      into triangles (five runs of each build, turn about, the middle taken), and the
      program is 7 MB smaller. The check builds what is handed out so, and then builds a
      circuit in it with mouse and keyboard, since the tests ran on the other build.
- **Thrown out: making one piece of the whole program** (`lto`, thin and fat). Measured
  beside it in the same runs: the solver and the chips are as fast as they were in every
  build, to within the 5 % by which two runs of the same build differ, and the frames
  gain nothing more. It would have cost two minutes more at every build.
- **Thrown out: letting the thread of the circuit wake less often.** It looked as if it
  took a third of what it takes when the window is put away. Timed four ways, the same
  work took 7, 10, 12 and 14 % of a processor in no order: a laptop changes the speed of
  its processor with the load, and a light load cannot be timed on it. Nothing was
  changed on those numbers.
- [x] **A measure for the next time** (`what_this_build_does_with_a_second`, in
      `looks.rs`): what a build does with a second of the processor, on six circuits and
      four pages, the same work every time. On this computer a second of the two motors
      and their board takes the solver 0.45 s, the tone 0.93 s, the motor on pulses 0.35 s;
      a circuit with an Arduino in it runs 3.1 to 3.9 times as fast as a watch; and a frame is
      laid out and cut up in 0.8 ms (the radio bench) to 2.4 ms (the home page).

### The folders, and the Store

- [x] **`store/`** is Kislap in the Microsoft Store, all of it: `README.md` (how an update
      is sent, step by step, and a table of what the Store has), `update.cmd` to
      double-click (it builds what is handed out, packs it, and makes a page with the four
      steps of an update and a button that copies each text and path), `LISTING.md` (every
      word of the listing: it was `docs/STORE.md`), `pictures/`, and `upload/`, where the
      package and the page are put, and nothing else.
- [x] **`dist/`** is sorted: `try/` has the program by itself, the newest; `setup/` the
      installer; `old/` the six packages and the programs of earlier versions.
- [x] **`tools/README.md`** says what each of the tools is for, by what one wants to do.
      The tools stay where they were: some two hundred lines of the documents and of the
      files they write name them by their paths.
- [x] **`tools\tidy.ps1`** frees what building leaves behind in `target-next`. It was
      80 GB. `target`, where the Kislap he runs was built, is left alone: it holds 32 GB,
      of which the program is a small part, and is his to clear.

### What these lines still leave open, said plainly

- **A circuit that runs still takes 43 % of a processor** on this computer, 34 of them
  for sixty frames a second. A frame is some 20 to 30 thousand triangles; nothing in it
  was found to be wasted, and nothing was made cheaper but the 7 % of the build.
- **A fault inside a graphics driver** closes a program with no chance to say anything:
  no note is written then. A mark that is set at the start and taken away after the first
  frame would let the next start know, and draw without the card. It is not in.
- **A fault still loses the circuit that was open** if it was not saved. Keeping a copy
  every minute, and offering it at the next start, is not in.
- **No computer whose card really fails was at hand.** The second start and the two
  windows were tried with a card made to fail by the program itself. Drawn by the
  processor, a frame takes 76 ms on this computer, and 184 ms in the 3D view: it can be
  used, slowly.
- **The second half of C3** (a table of the instructions of a program, made once) and
  everything else of the pass that was planned are as they were: see below.

### The next pass, in the order it will be taken

As it stood: M6 (the supply of a board: what its regulator gives, a motor on the battery of
the chip, the brown-out), the second half of C3, M4 (steppers, with the ULN2003 of M2), the
relay and MOSFET modules of M2, L1 (the lessons for the club's parts and for the ESP32), U2
(net labels), G8 (the voice made smaller: it is 140 MB of the 162), M5 (brushless motors
and what controls them), then A1 to A3 (the four-wire bus, nRF24L01+, LoRa). And from this
pass: the mark that tells of a start that failed, and a copy of the circuit kept against
a fault.

## Version 0.1.10: what keeps up (the ninth message, of 9 December 2026)

What he asked, in his words, with the submission to the Store on his screen: "ok while
waiting for this, lets continue the work for this app." The work is the long list, and
its next pass was written down at the end of 0.1.9. This one took the two lines of it
that were about what Kislap already has and does badly: three circuits that did not keep
up with a watch, and a chip that takes a third of a second for every second of a board.
What is new to see is nothing; what is new is that it runs.

### Done, each tried by a test

- [x] **S1: a solver that works with what is in its matrix** (`linalg.rs`, `sim.rs`). The
      matrix of a circuit is mostly nothing, and it was factored as if it were full. The
      solver is now told where a matrix can have something (the wiring), finds an order of
      its pivots that keeps the nothing (Markowitz's rule, with a pivot that must be a
      tenth of the largest in its column), and keeps that order for as long as the
      numbers allow. The equations are written for the unknowns that are solved for
      alone: what hangs on a pin of a board that nothing is joined to stands behind them
      and is set afterwards, with no matrix to copy and pick out of. Factoring 32
      unknowns takes 0.9 millionths of a second where it took 6.4. In a test every matrix
      is looked through for an entry that a part wrote where it did not say it would.
- [x] **S1: fewer solvings** (`sim.rs`, `device.rs`). A solving sets out from where the
      unknowns were heading. A junction that conducts and is asked for less is brought to
      where it passes what it is asked for, and not down a thermal voltage at each try. A
      solving that comes no nearer in six tries is given up and tried with a shorter step,
      and the step is held down while solvings fail. A step is brought back up one level
      at each calm step where its error would allow two. A diode is worked out in two
      steps and not in a loop (the Wright omega function, to thirteen figures).
- [x] **S1: a step is judged by what can be seen** (`sim.rs`, `units.rs`). A small
      capacitance is allowed ten picocoulombs, a coil is judged against the largest
      current it has carried, and the hundred picofarads that a driver and a servo have
      for the solver's sake (0.1.9) are solved for and not judged.
- [x] **What that comes to**, counted, for a second of each circuit: the two motors and
      their board ask for 139 thousand solvings where they asked for 406 thousand; the
      tone from two transistors for 0.69 million where it asked for 2.34 million; the motor
      on pulses for 363 thousand where it asked for 687 thousand. Ten more circuits ask
      for about a half to nine tenths of what they did (the blinker, the timer, the
      amplifier, the radio, the rectifier, the dimmer, the supply, the ATtiny, the
      circuit that rings, the knob), and the rest for what they did. Over all 47 circuits
      and every node of each, what is shown moved by less than a thousandth of the node's
      effective value.
- [x] **C3, its first half: the chip is told of the time when something is due**
      (`kislap-avr`: `lib.rs`, `io.rs`). The timers of an ATmega328P say how long nothing
      will happen in them, and are told then and before the program looks at them: 0.57
      million times a second while a sketch waits, where it was 1.4 million. A pin a
      timer moves now moves at the instruction it is due at, not at the next microsecond.
- [x] **The words of the circuit** (`examples.rs`): "Two motors and a board" no longer
      says that its clock goes slower than a watch, but that it may on a small computer.

### How fast it is now, and under what that was taken

On the computer Kislap is made on (a laptop with an i5-8250U), in the application,
**while that computer ran two other Kislaps and a browser**: the two motors and their
board at 0.85 to 1.0 of the speed of a watch while their pulses run (it was 0.13); the tone
from two transistors at 0.65 to 0.85 (it was 0.2); the motor on pulses at 1.0 (it was
0.8). Without a window, the same three run at 0.8 to 0.9, 1.2 and 2.8 of the speed of a
watch (they ran at 0.16, 0.23 and 1.05). The chip of a board runs 3.1 times as fast as a
real one, by the time the processor worked for it (it ran 2.8 times as fast). These are to
be taken again on a computer that does nothing else. What does not depend on the computer
is the counts above, and a test holds each circuit to them
(`no_example_asks_more_of_the_solver_than_it_did`).

### What these lines still leave open, said plainly

- **S1**: the tone still asks for 0.69 million solvings a second, because every time its
  two transistors change places they do so in less than a nanosecond, and that is
  followed. A transistor with the time its charge takes to cross the base would change
  places in a few nanoseconds, as a real one does; it is not in. On a computer slower
  than this one the tone and the two motors do not keep up. And the largest current a
  coil has carried is never forgotten: after the rush of a motor that starts, what it
  carries later is held to a thousandth of the rush and not of itself. What the
  oscilloscope shows is stepped at a 25th of a division all the same.
- **C3**: the chip still reads and takes apart every instruction each time it runs it,
  and that is most of what it costs now. A table made when a program is loaded is the
  second half. The ATtiny85 and the PICs are told of the time as before.
- **Everything else of the pass that was planned** is as it was: M6 (the supply of a
  board), M4 (steppers, with the ULN2003), the relay and MOSFET modules, L1 (lessons),
  U2 (net labels), G8 (the voice made smaller), M5, A1 to A3.

### The next pass, in the order it will be taken

M6 (the supply of a board: what its regulator gives, a motor on the battery of the chip,
the brown-out), the second half of C3, M4 (steppers, with the ULN2003 of M2), the relay
and MOSFET modules of M2, L1 (the lessons for the club's parts and for the ESP32), U2
(net labels), G8 (the voice made smaller: it is 140 MB of the 169), M5 (brushless motors
and what controls them), then A1 to A3 (the four-wire bus, nRF24L01+, LoRa).

## Version 0.1.9: what drives a motor, and servos (the eighth message, of 9 December 2026)

What he asked, in his words: "finish the unfinished, finish the Next. also can you make a
more detailed info on what I should do here on the For you part." The second was answered
where he asked it, and is kept under "What only he can do" below. The first is the long
list again. One pass does not finish it and the next will not either: what is still open
is said plainly at the end of this section, as before. This pass took M2 and M3, because
a motor without what drives it is half a thing, and a servo is the first motor most
students hold.

### Done, each tried by a test

- [x] **M2, its bridges: five drivers** (`units.rs`, `unitlive.rs`, `unitsym.rs`,
      `unitpanel.rs`, `view3d/units.rs`; the figures are in `docs/RESEARCH.md`, 9.1). The
      L298N on its red board, the L293D, the TB6612FNG, the DRV8833 and the MX1508. Each
      has the figures of its maker's datasheet: what its transistors keep for themselves
      (2.6 V at 1 A for the L298N; half an ohm or less for the three built of MOSFETs),
      what a bridge stands, the voltages it runs on, where an input is high and low and
      what one left alone does, what it takes when it drives nothing, how hot it may get.
      To the solver a driver is eight switches with their diodes. So a motor behind it is
      driven, braked (both its ends on one rail) and let go (its current goes back into
      the supply through the diodes) as in the real thing, and pulses on an input set the
      speed, with nothing stepped by hand. Beside the solver: the table of each chip (an
      enable and two inputs; a pin for pulses, two inputs and STBY; two inputs to a
      bridge), an input between low and high keeps what it understood, and a chip that is
      too hot switches itself off and comes back when it has cooled. The red board has the
      regulator that makes its 5 V, which needs 7 V, and the jumpers that hold ENA and ENB
      high. The panel says what each bridge does and why, what is missing when nothing
      turns (no supply, asleep, its logic too low, a pin of 3.3 V that an MX1508 on 7.4 V
      does not take for high), and what the chip does between two pulses: the L298N and
      the L293D let go, the others brake. Tried: what each keeps against its datasheet, at
      the current the datasheet gives; both ways, braked and let go, with a TT motor on
      each; what each says it lacks; pulses against speed for both kinds; too hot.
- [x] **M3: servos** (the same files; `docs/RESEARCH.md`, 9.2). The SG90, the MG90S, the
      MG996R, and the FS90R that turns without end. Each is given by what it is sold
      with: its voltage, the time it takes for sixty degrees, what it takes moving, held
      and at rest, its torque held, how closely it follows a pulse. Inside is the motor
      of M1 with its gears behind four switches, and beside the solver what the chip of
      every servo does: it measures the width of each pulse, compares it with where the
      horn is, and drives the motor for a time that grows with the difference, once for
      every pulse. So it moves at the speed it is sold with, takes what it takes held
      still at the start of a move and against a stop, stands still inside its dead band,
      and is limp without pulses. 544 µs is 0° and 2400 µs is 180°, as the Servo library
      of the Arduino sends them; its stops are five degrees further out. A load on its
      horn and a hand that holds it are set in its panel. Its symbol has a dial and a
      horn that turns; in 3D the blue case of nine grams and the black one of the
      standard size, each with its horn. Tried: where it stands for a pulse, to within
      what it follows; sixty degrees in the time it is sold with; its three currents;
      both stops; limp; a hand on it; a pin of 3.3 V; the FS90R's speed against the
      width of its pulses.
- [x] **Sketches for them, with the libraries unchanged** (`assets/firmware/motors`,
      `servo-knob` and `servo-sweep`; `assets/esp/sketches/esp-servo`). On the Arduino the
      Servo library that comes with its IDE runs as it is, on timer 1, and `analogWrite`
      gives the pulses of a bridge. The sketch for the ESP32 makes its pulses with LEDC at
      50 Hz and 14 bits, which is what `ESP32Servo` does underneath, and serves a page with
      a slider.
- [x] **Four circuits to open, on a shelf of their own: "Things that move"**
      (`examples.rs`). A motor turned both ways by hand, with two switches and an L298N;
      two motors and a board, which go forwards, turn and go back; a knob and a servo;
      and, with the ESP32 family, a page with a slider that turns a servo. The motor on
      pulses of 0.1.8 stands on the same shelf. There are 47 circuits now, on ten shelves.
- [x] **L1, its first two lessons** (`lessons.rs`, on the shelf of parts, spoken): "A motor
      that turns both ways: the H-bridge" and "A servo: an angle in the width of a pulse".
      Both can be watched by everybody: they begin on a circuit of 0.1.0 and say where the
      club has the real thing. A test reads the figures off their sheets and measures a
      driver and a servo against them. 153 lessons.
- [x] **A sixteenth kind of supply** (`variety.rs`): two lithium cells in a holder, 7.4 V,
      which is what a robot kit comes with. A 9 V block sags to 8.4 V and gets hot with two
      motors on it, in Kislap as on a table.
- [x] **Faults found on the way** (`docs/LEARNED.md`, 37 to 50): at the moment two diodes
      of a bridge let go together the solver had no answer, and tried for ever (each
      output has its hundred picofarads now, and every test of a circuit gives up after
      two minutes and says where it stood); the rush of every start made a motor "96 °C"
      a second later; a reading of nothing was "-20.7 pV" in the box under the pointer; a
      value too long for its column pushed a whole panel out of sight; the width of a
      pulse was read off the wrong end of a step, so that a servo stood at 89.6°; the
      panel of the L298N said that half the pulses are half the speed, which they are not
      for a bridge that lets go between them; a name was written across the leg of its
      own part; a test of steadiness failed when the computer was busy; the lesson about
      the H-bridge said 1.6 V where the circuit shows 1.5 V; the last step of both
      lessons lit the bar while it spoke of a motor; and the circuit of two motors ran at
      a twentieth of the speed of a watch while its pulses ran (the next line).
- [x] **Circuits with a board cost the solver half of what they did** (`kislap-sim`,
      `sim.rs`; `docs/LEARNED.md`, 48 and 49). A board is a source in the solver for each
      of its pins, and most pins of a board are joined to nothing: a source that hangs so
      is no longer solved for with the rest, and what a sketch does to an open pin no
      longer sends the solver back to short steps. And the step after the first step that
      follows a sudden change is not judged by an estimate that sets out from the jump.
      Leaving out what hangs changes no figure at all; not judging that one step changes
      the sixth. Measured in the application: the circuit of two motors went from a
      twentieth of the speed of a watch to an eighth while its pulses run, and from six
      tenths to the speed of a watch otherwise.

### What these lines still leave open, said plainly

- **M2**: the ULN2003, a MOSFET module and a relay module are not in. The ULN2003 comes
  with the stepper (M4). The DRV8833 does not limit its current, and the red board has
  no resistors to sense it with. The heat of a driver is one figure for the chip, not one
  for each bridge.
- **M3**: `ESP32Servo` itself and the PCA9685 are not in. What is set on a horn resists
  as friction does; a weight on an arm, which pulls one way, waits for the workshop (W).
  A servo here does not jitter and does not overshoot.
- **M6**: that a servo or a motor on the 5 V pin of a board pulls the board down is said
  in words, in its panel and in the lesson, and is not simulated: a board in Kislap is
  fed by nothing that can sag. It is the first thing of the next pass.
- **L1**: two lessons of the eight that `docs/LESSONS.md` has under "What moves", and
  none yet for the ESP32, the regulators, the 555 or the relay. Somebody who is not a
  member can watch the two and cannot open the circuits they end on.
- **How fast it runs**: "Two motors and a board" runs at an eighth of the speed of a
  watch while its pulses run (on the computer Kislap is made on), and says so in its
  words. Two more do not keep up there: the tone from two transistors, at a fifth since
  0.1.0, and the motor on pulses of 0.1.8, at eight tenths. The other forty-four do. A
  test counts what each asks of the solver and holds it to that
  (`no_example_asks_more_of_the_solver_than_it_did`); none times it, because a test by
  the clock fails on a busy computer. Two things would mend it, and neither is small: a
  solver that keeps the pattern of its matrix from one sum to the next and does not work
  through the nothing in it (S1), and the chip of a board run from one of its events to
  the next, not sixteen cycles at a time: it takes half a second for every second of the
  circuit by itself (C3, new).

### What only he can do, as it was said to him on 9 December

1. Leave the club's own script alone ("Untitled project", with `syncForm` in it). It
   was put back and is the club's.
2. In the project "Kislap club list": Deploy, Manage deployments, the pencil, Version:
   New version, Deploy. Then open the address that ends in `Qy08Wzi_kQ/exec` with
   `?id=` and his own address after it: the answer has to hold `"name"`.
3. A row for whoever tries Kislap at the Store, in the tab "Form Responses 1": the address
   `store.tester@kislap.example`, first name `Store`, last name `Tester`.
4. `CONTEXT.md`: keep it beside the project, as it is, or say that it may be published.
5. If he likes, try the package before it is sent in (`docs/STORE.md`, "What is not
   checked here": Developer Mode).
6. Send it in: `docs/STORE.md`, section by section.

**What became of these, the same day.** 2, 3 and 6 are done; 1 held; 4 and 5 are as they
were. The script of the list is at its third version. The second tells a member's name:
the first version went on answering until "New version" was chosen in the window of the
deployment, and that field cannot be changed before the pencil is pressed. The third reads
another sheet. The tester's row was typed into the sheet the registration website writes
to, and the list went on saying no: `SHEET_ID` named an earlier sheet of the same form,
with the same fourteen members in it, to which nobody is added any more. He copied the
ID of the right one out of its address. The Kislap that was sent in then signed in with
the tester's address against the real list and was greeted as "Store Tester". Partner
Center took the package with the warning it gives every desktop program ("runFullTrust
requires approval"), which the reason under "Submission options" answers, and the
submission went to certification at noon. `tools/make_store_page.py` makes the page he
worked from: every text and every path of `docs/STORE.md` with a button that copies it.

### The next pass, in the order it will be taken

M6 (the supply of a board: what its regulator gives, a motor on the battery of the chip,
the brown-out), S1 and C3 (a solver and a chip that keep up with a bridge on pulses), M4
(steppers, with the ULN2003 of M2), the relay and MOSFET modules of M2, L1 (the lessons
for the club's parts and for the ESP32), U2 (net labels), G8 (the voice made smaller: it
is 140 MB of the 169), M5 (brushless motors and what controls them), then A1 to A3 (the
four-wire bus, nRF24L01+, LoRa).

## Version 0.1.8: things that move, and two instruments (the seventh message of 8 December 2026, finished on the 9th)

What he asked, in his words: "proceed finishing the app. we will update soon the website
after we upload the app to the microsoft store. first we need to finish the pending task.
and we need to fix any functionality and visual bug." So the order is his: the long list
first, then the Store, then the website. The list is worked through in passes, each of
which leaves Kislap whole, checked and packed. This is the first.

### Done, each tried by a test

- [x] **M1: motors with brushes** (`units.rs`, `unitlive.rs`, `unitsym.rs`, `unitpanel.rs`,
      `view3d/units.rs`). Six part numbers: the 130 (Mabuchi's FA-130RA-18100), the yellow
      TT gear motor at 1:48 and 1:120, and the N20 with a gearbox at 1:30, 1:100 and 1:298
      (Pololu's figures for 6 V, high power). Each is given by what it is sold with: its
      voltage, its speed and current with nothing on its shaft, its current and its torque
      held still, its gears. To the solver it is its winding and, behind that, the shaft as
      a capacitor: what is across it is what the motor generates as it turns, and a current
      into it is a torque. Nothing is stepped by hand, so a motor on pulses, on a transistor
      or on a battery that sags is right by itself. Beside the solver: dry friction, which
      holds a shaft that rests and pushes against one that turns, so that too little
      voltage only makes it hum; the load on the shaft, set in its panel as a share of what
      stalls it; and a hand that holds it. Its symbol has a mark that goes round as fast as
      the shaft, and is a ring when that is too fast to see; in 3D a propeller or a wheel
      does the same. It gets hot held still, and burns. Its panel says why it takes less
      when it runs, that current is torque, and what has to drive it. One circuit to open,
      "A motor and its speed": pulses through a MOSFET, with the diode across the motor.
      Tried for all six: free speed and idle current to a hundredth, the current held still
      and its heat, the rush at the start, half a load against a sum by hand, a load that
      stalls it, backwards, too little to start, running out when it is switched off.
- [x] **U6, its first part: cursors on the oscilloscope** (`scope.rs`). A button in the
      corner of the screen puts two lines on it, A and B, which a hand drags. Beside the
      screen: where each stands, the time between them and how often something that long
      happens in a second, and what the chosen trace is under each and by how much it
      differs. Tried on a sine of 1 kHz: half a screen apart reads "Δt 1.00 ms  1/Δt
      1.00 kHz", and a drag moves the nearer one. The choice of trigger and X-Y are still
      open.
- [x] **S2: the frequency response** (`response.rs`; a Bode plot). The button under the
      cursors sweeps the generator of the circuit over two decades each way from where it
      is set, ten frequencies to a decade, and plots what every probe shows of it: decibels
      above, degrees below, over the frequency on a scale of decades, read off under the
      pointer. It is measured, not worked out: for each frequency the circuit is run until
      its probes repeat and a whole number of periods is weighed against a sine and a
      cosine, as a network analyser does. So it holds for any circuit, at the level the
      generator is set to; an amplifier's capacitors are filled before the first sine.
      Under the plot it says what it found: "CH2 lets the low frequencies through and is
      3 dB down at 1.03 kHz". Tried: the filter that comes with Kislap against its formula
      at all 41 frequencies (to a hundredth and a degree), its corner to three thousandths,
      the amplifier that comes with Kislap, a band with two corners, and the window itself.
- [x] **What is read off a part that switches fast** (`reading.rs`, `kislap_sim::Gauge`).
      The panel of the running motor said "Voltage 33.4 mV": the figure of a part was what
      it was at the end of each frame, which for a circuit that switches a thousand times
      a second is another figure sixty times a second, and none of them what a meter
      shows. The solver now keeps, for every node and for two gauges on every part, what
      was read summed over time and its square summed over time. From those the
      application knows whether a part does as much within the frames as between them,
      and then reads it as a meter does: its mean, or its RMS where it swings about
      nothing (a lamp on the mains: "Voltage, RMS 220 V"), written anew five times a
      second. The panel says which. The cards under the figures, the box that comes up
      when the pointer rests on a part, and the voltmeter and the ammeter of the circuit
      go by the same figures. A part that can be followed is shown as it is in each
      instant, as before. Tried: pulses, the mains, a ripple of twenty millivolts, a slow
      wave, a blink, a capacitor that fills, the band between slow and fast, the motor's
      own circuit in the application, and a voltmeter across that motor.
- [x] **The words of every circuit, read for holes** (`looks.rs`). What is drawn is read
      for a run of spaces in the middle of a sentence, and the source itself is read,
      every string of every file as the compiler reads it: 22 500 of them.
- [x] **No wire through a name** (`looks.rs`, `symbols.rs`). In every circuit that comes
      with Kislap, no wire runs through the name or the value of a part: the names of a
      part with legs on both sides may go under it or over it where neither side is clear.
- [x] **Faults found on the way** (`docs/LEARNED.md`, 25 to 36): the names of a lamp or a
      motor that stands upright were written across the wire that comes down to it; a
      battery that feeds something in pulses said "6 V" and "6.00 V" by turns, and so did
      the leakage of a diode, the sentences of the regulators and the 555, the box under
      the pointer and the meters on the drawing; the last frequency under the new plot
      was cut off at its edge; a measurement was taken a step of the solver after the
      moment it was asked for; the corner of a filter, found on a straight line between
      two points, was half a per cent low; the words of the motor's circuit had five
      holes in them; the winding of the motor rang with the few picofarads of the
      transistor after every pulse, which cost the solver nine hundred steps a pulse; a
      voltmeter across that motor showed a third of a volt the wrong way; two readings
      a whole period apart differed by "-7.45 nV" between the cursors; the oscilloscope
      called three levels with jumps between them "a sawtooth"; a wire ran through the
      name of a part in four circuits, three of them since 0.1.1; and a lesson that is
      played in a hurry, as the check plays it, now and then pressed the cross of its own
      bar while the bar was on its way out of the hand's way.

### What these lines still leave open, said plainly

- **M1**: no encoder on the shaft, and nothing is fastened to it yet (that is stage W).
  The torque that is told is reckoned from the figures a motor is sold with, which for
  the cheap ones are rough.
- **U6**: the trigger is still the first channel, rising, at the middle of its swing; no
  X-Y.
- **S2**: one generator, the first of the circuit, and always two decades each way. A
  board does not run its program during a sweep.
- **What is read off a part**: the pins of a board and of a chip are still shown as they
  are at the end of each frame. A MOSFET has no diode from its source to its drain yet,
  which a bridge of four of them will need (M2). And the circuit of the motor asks more
  of the solver than a slow computer gives in the time it has: it then runs slower than
  the clock, as any circuit does that is too much for the computer, and says how much
  slower where the pointer rests on the count of steps at the foot.

### The next pass, in the order it will be taken

L1 (lessons for the motor, the ESP32 and the club's parts, written and spoken), U2 (net
labels), M2 (L298N, L293D, TB6612FNG: what drives a motor both ways), M3 (servos), G8
(the voice made smaller: it is 138 MB of the 165), then A1 to A3 (the four-wire bus,
nRF24L01+, LoRa).

## Version 0.1.7: a name, a home page that is alive, and what a first release needs (the sixth message of 8 December 2026)

What he asked, in his words: of the line "Signed in as 26•••81 since 8 December 2026",
"the name should be displayed here"; of the home page, "can you improve the layout of this
interface? it looks bland, slop, lacks icons, graphics, and cool animations and idle
animations, and animations of Kisla"; and "before we upload on the microsoft store. we need
to finish the unfinished task from the Next, and validate the functionalities of everything
again, as we may find visual bugs, functionality bug, and more."

### Done, each tried by a test

- [x] **The name of a member** (`tools/club/Code.gs`, `club.rs`, `clubpage.rs`). The script
      of the list tells a member the name in their own row (`"name"`, and the given names
      as `"first"` where it can tell them), found by the headings of the sheet: one column
      for the whole name, or one for the first and one for the last; a name written family
      name first is turned round. Kislap keeps it with the pass, says "Signed in as Maria
      Clara Santos since 8 December 2026" on the page of the club and on the home page,
      welcomes by it, and Kisla greets by it. A list that tells no name is shown as before,
      with most of what was typed left out. `TELL_NAME = false` in the script keeps the
      names in the sheet. `docs/PRIVACY.md` and `tools/club/README.md` say what that
      means: whoever knows the address or the number of a member can learn that member's
      name. Tried: the script without Google (113 questions), the answers as Kislap reads
      them, a window test that signs a member in and reads her name on the page, and the
      look of both pages with the longest name that is kept (sixty letters).
      Later the same day the script was made ready for a sheet as people fill one in: a
      name typed all in capitals is written as a name is ("TALOSIG, JAN CLYDE B." is "Jan
      Clyde B. Talosig", greeted as Jan Clyde), "Jr." after a comma stays behind the name,
      what stands in brackets after a heading is not taken for the heading ("Full name (as
      on your school ID)" is a name, not a school), the name in a game, of an account or
      on a payment is not taken for the member's, and `NAME_COLUMN` names the column
      outright where the script would pick the wrong one.
      **He has to put the new script in the place of the old one** (`tools/club/README.md`,
      "Changing things later"): paste, put the ID back, save, Deploy, Manage deployments,
      the pencil, New version, Deploy. Until then Kislap shows what it showed before.
- [x] **The home page is alive** (`home.rs`; `docs/DESIGN.md`, rule 9, says what that is
      and is not). At its head a circuit runs: a battery, a resistor and an LED in a loop,
      the current going round as dots, the LED lit and breathing. Kisla stands beside it:
      she arrives when the page opens, greets by the hour and by name, does fifteen things
      of her own in turn while nothing is done, takes up what goes with whatever the
      pointer is on (an antenna for the radio bench, a book for the lessons, a program for
      Blink) and says a line about it, and answers a press on her. The four ways into the
      other rooms each have a drawing that does one small thing (a sign to play that beats,
      a ring that goes out from a target, three stages done in turn, an antenna that
      sends), and lessons and practice have a line that says how much is done. Every
      circuit card has the sign that it runs. The parts of the page come in one after
      another. Nothing that is written moves. Tried: every film of Kisla that the page
      names is one of her 148; the look of the page in every size and scale, for a guest,
      a member, and a member with the longest name.
- [x] **U1: copy, paste, cut and another of the same** (`clip.rs`). Ctrl+C, Ctrl+V, Ctrl+X,
      Ctrl+D: the parts that are selected, the wires that are selected and the wires that
      run between those parts; put down beside where they were and selected, each paste a
      little further aside; one step of undo takes it back. What is copied is on the
      clipboard of the computer as words, so that it can be pasted into another Kislap or
      sent to somebody. A part of the Arcade Club is not put down for somebody who is not
      signed in. Tried with the keys, in the application without a window.
- [x] **Everything validated again, and then again**: the whole of `tools\check.ps1`, and
      the pictures of the home page looked at by eye. The second run found a fault the first
      had not (the next line); the whole was run once more after it was mended.
- [x] **What is said of a part that switches faster than can be followed** (`unitlive.rs`,
      `units.rs`, `app.rs`, `inspector.rs`; `docs/LEARNED.md`, 23 and 24). In the lamp
      dimmer the panel said "Conducting 68 % of the time", then 27, then 66, four times a
      second, and "Off" in between; the DIAC "Blocking" and "Breaking over" by turns; the
      lamp "Glowing with 40 % of its light", then 44, then 39, its filament 1.05, 1.07,
      1.08 kΩ, and its halo shimmered. A 555 made to run at a hundred hertz, as its
      circuit proposes, said the same kind of thing. Each figure was made of what the
      part happened to be doing in the frames in which it was looked at. Now each is
      measured in the time of the circuit, from one switching to the next, and is one
      figure: "Conducting 56 % of the time", "Glowing with 46 % of its light", "Now its
      filament is 1.07 kΩ". A thyristor is fired at the moment it reaches its mark and not
      a step of the solver later, so every half wave of the dimmer is like the one before,
      on the oscilloscope as well. The lamp is drawn as bright as it is on average; a 555
      that is too quick to follow lights its output and its discharge leg each as much as
      it is on. Tried: the measure by itself, the dimmer and the 555 on the bench of the
      tests with looks as uneven as frames, and the panel of the application itself, read
      for two seconds.

### What of this list a first release needs, said plainly

More than sixty lines of this file are not ticked. They are not one task: they are the
plan of a year. Sorted by what they are:

| what | about how many | how large |
|---|---|---|
| Motors, servos, steppers, brushless and their drivers (M1 to M6) | 6 | weeks: each is a model, a symbol, a body in 3D, a panel and a test |
| The workshop for 3D designs (W1 to W4) | 4 | a new section of the application: months |
| The board: footprints, tracks, Gerber (B1 to B5) | 5 | a new section of the application: months |
| Radios on the buses of a board, and an SDR (A1 to A5) | 5 | weeks each |
| The rest of the ESP32 (TLS, Bluetooth, Zigbee, a file system, its lessons) | 15 | weeks |
| More parts, chips and boards (P, C) | 6 | weeks |
| The simulator: Bode plot, spectrum, sweeps, a second opinion (S) | 7 | days to weeks each |
| The editor and the instruments (U2 to U10) | 9 | days each |
| The radio bench (R), lessons, voice and films (L), the website and the size (G) | 7 | days each |

None of them stands between Kislap and the Store. What a first release needs is that
what it has works, looks right and says honestly what it is: that is what the check, the
ledger of tests and the pages about privacy and the licence are for, and they are done.
The Store takes updates, and every member gets them by themselves: the motors can be
0.2, the board 0.3.

**If he wants more in before it goes in, this is the order to take them**, by how much a
student would miss them: the lessons for the ESP32 and the club's parts (L1); the cursors
of the oscilloscope (U6) and the Bode plot (S2); net labels (U2); the voice made smaller
(G8); a DC motor with a driver (M1, M2); then the radios (A1 to A3).

## Version 0.1.6: a whole test, more lessons, and what was learnt (the third message of 8 December 2026)

What he asked, in his words: "please make a whole test on every functionality, every UI.
every lessons, every animations, etc. Also we need more lessions, tutorials, etc. at least
500 maybe? including applications, application lessons where we have this certain problem
like designing an antenna for a ship's radar, using concepts and solving, we will build
that radar/antenna. same thing with: we have a certain problem where we need to design this
certain circuit for this certain situation/product, so we apply the concepts and solving to
create the circuit. Make sure no check/verification gets slip out. all must run a check.
Proceed the Next, addressing the not yet done and some problems or limitations. make sure
to document everything. specially the mistakes so we can learn from them, and the
successes, so we can improve them".

Four files hold the answer, and this section only points into them:

- `docs/TESTS.md`: every test there is, by name, the step of the check that runs it, what
  a test of the look holds against a screen, and **what no test checks**. It is written by
  `tools/tests_ledger.py`, and the check fails when a test was not run.
- `docs/LEARNED.md`: the nineteen faults of this version, each with how it was found, what
  was changed and the rule taken from it; and what went well and is to be done again.
- `docs/LESSONS.md`: what there is, what each kind of lesson is held to, how one is added,
  and the list, by chapter of the three books, of what would make it five hundred.
- `tools/check.ps1`: the check itself, eleven steps, about 35 minutes.

### Done, each tried by a test

- [x] **Every page, to its last line** (`looks.rs`). A page is drawn without a window and
      read as a list of shapes, in the window a run opens, in the smallest there is, at 125
      and 150 per cent, and once in a window tall enough for all of it. It is read to its
      foot: "More below" is pressed until there is no more, and what scrolls without that
      sign is turned with the wheel. New pages: both menus that were missing, every stage
      of every application, the three books, every practice problem with its hint and
      answered rightly and wrongly, the opening and the closing moment by moment, the
      question about unsaved work, the toasts, the home page with five recent files.
      New kinds of fault: words cut off at the top or the foot; a list of parts that is
      longer than the window it is looked at in, and so was not read to its end.
- [x] **Every lesson, alone and in a row.** All 151 are played and read step by step, side
      by side (a minute), and then once more one after another in one application with the
      3D views drawn (seven minutes): what one lesson leaves behind may not spoil the
      next. What is wrong with a step is a fault now, not a note. The name a lesson gives
      to what it has lit may lie on nothing that is written and on nothing to press.
- [x] **Everything pressed** (`nothing_breaks_when_anything_is_pressed`). 148 places: the
      bench with three circuits, the panel of one part of every kind there is, every page,
      window and menu. Some 11 400 presses; after each that changes the screen, what it
      brought up is read like a page. It may not break the application, and nothing may be
      impossible to press where it is drawn. A quarter of an hour.
- [x] **Nothing reaches outside while tests run** (`outside.rs`). The windows of Windows
      in which a file is chosen, the compilers, the network: one door, shut in a test. A
      test reads the source and fails if anything goes round it.
- [x] **Every sum** (`sums.rs`). 444 written sums (sheets, formulas, the solutions of the
      problems, the stages of the applications) are worked again by the machine and have to
      come out as written.
- [x] **Every practice problem against the simulator**, and its worked lesson with the
      numbers of that lesson; a problem in which the circuit is changed is solved by the
      resistor its solution names.
- [x] **No test slips out** (`tools/tests_ledger.py`, step `every`). Cargo is asked which
      tests there are, in all six crates, those marked `#[ignore]` too: 371 tests. Each
      has to be found by name in what the check printed, with `ok` after it. One is never
      run, and is written down with its reason.
- [x] **What is written counts what there is.** A test reads the README and
      `docs/LESSONS.md` and holds every count in them to the source.
- [x] **More to learn from.** 151 lessons (114 before) on 12 shelves; 43 practice problems
      (14 before), each run in the simulator and each with a lesson that works one like it;
      18 things to design in 87 stages (10 in 51 before). The new shelf, **Design it: from
      a need to a circuit**, is what he described: a need, the idea as blocks, every sum,
      the parts that are sold, the check, and at the end the circuit built and measured.
      It begins with **the antenna of a ship's radar** (how far it can see over the curve
      of the sea, why X band, the width of the beam from the length of the bar, the gain,
      the slots of the waveguide, range from the echo) and goes on with a 5 V supply, a
      filter, an amplifier, a flasher, a temperature alarm and a battery gauge. The radar
      is also an application of seven stages on the Apply page. All 252 new steps are
      spoken. The applications now put 115 of the 683 sections of the three books to use
      (82 before).
- [x] **Faults found on the way** (all nineteen are in `docs/LEARNED.md`): the hint of
      every practice problem was cut off after forty letters; the menu of practice problems
      drew over its own first line; "More below" could not be pressed where text lay under
      it; titles on the page of lessons ran out of their cards; a third line was cut off at
      125 per cent; a lesson was spoilt by the one before it; a sum that did not come out;
      a worked example of mine that the simulator showed to be saturated; three sentences
      that said a part was missing which had been added; the name of what a lesson lights
      covered what it named, in every lesson; "Leave practice" ran out of the panel after a
      wrong answer; a sentence about a diode under problems without one; the oscilloscope
      called a loaded sine a triangle.

### What is not done, said plainly

- **Five hundred lessons.** There are 151. The 374 that would make it 525 are listed in
  `docs/LESSONS.md` by chapter of Boylestad, Frenzel and Tomasi, with what each kind
  costs to make: a worked problem is about an hour, most of it the words, and half a
  minute of voice for every step.
- **The radar is a lesson and an application, not a part.** The radio bench has no
  scanner, no waveguide and no X band: the lesson shows the beam of a Yagi in 3D and says
  so. A slotted array on the bench is work for the stage of the radios (R).
- **What the practice problems ask** is one figure: a voltage, a current or a power. A
  gain, a time constant or a peak are asked by none; the design lessons do those at the
  board.
- **The lessons of the Arcade Club's parts** (the ESP32 family, the 555, regulators,
  relays) are still to be written: every lesson there is begins with a circuit that is
  open to everybody.
- **The voice is 138 MB now** (11 459 seconds), and the program that holds it
  165 MB. G8 (the voice as Vorbis, a fifth of the size) is the next thing to do
  for the size, and was not done in this pass.
- **What no test checks** is listed in `docs/TESTS.md`: whether a lesson teaches well,
  what the voice sounds like, colours, the 3D view where there is no graphics card, real
  hardware.
- None of the stages M, W, B, A, E4 below was touched.

### What waits for him

1. The same as before (the section below): open the club's list, send Kislap in, say
   whether `CONTEXT.md` goes on GitHub, say when the website may change.
2. The package to send is now `dist\Kislap-1.1.6.0.msix`.
3. **The club's sheet has a script of its own** (a function `syncForm`), which the first
   instructions told him to paste over (the fourth message of 8 December: "should I
   syncForm?"). `tools/club/README.md` was written again: Kislap's script goes in a project
   of its own at script.google.com, with the ID of the sheet in `SHEET_ID`, and the club's
   script is put back and left alone. He does that, tries the address in a browser, and
   puts it in `club.json`.
   **Done the same day:** the script runs in a project of its own, reads the tab "Form
   Responses 1" by its columns "School / Personal Email" and "Student ID Number" (28
   entries), and answers anyone without a sign-in; `club.json` names it (`aa80bcc`).
   Tried from here with addresses that are not on the list, through GitHub as Kislap
   goes: `false`. A member's own address is his to try.

## One Kislap, a home page, and the Store (the second message of 8 December 2026)

What he asked, in his words, shortened: "for the ver 0.1.5, we can upload that to the
microsoft. but we need to make a log in page. a simple one. just to check if they are in
this list [a Google Sheet] ... this list is dynamic, and people are going to get added more
... can we use this as a database? ... so we can just release one version. but we can just
restrict the access of advanced features if they are not part of the Arcade Club"; "for my
PIC code, just make some examples, dont use my code"; "dont showcase the workbench on opening
the app, specially for first time users. go and showcase the home tab"; "check the Next task
too if there are still unfinished updates and issues, and bugs, so run the checks well. and
make sure to properly document everything". He gave the product identity of the Store and
the repository on GitHub, <https://github.com/JanClyde05/Kislap>, which he made public.

### Done, each tried by a test

- [x] **One Kislap in place of two** (`edition.rs`). The feature `public` and the Kislap that
      said 0.1.1 are gone. Whether a member of the Arcade Club is signed in is one thing
      known to the whole program while it runs. What is open to everybody is still written
      down by name (45 tiles, 25 circuits: what 0.1.0 had); the rest (30 tiles, 17 circuits)
      opens when a member signs in.
- [x] **What is the club's is shown with a lock, not hidden.** The tiles of the palette, the
      parts found by their number, the circuits of the Examples menu and of the Apply page
      are all there for everybody; those of the club are faint and carry a lock, and a press
      on one opens the page where a member signs in, which says what was pressed. A file
      with a part of the club in it is not opened for somebody who is not signed in, and the
      page says why. Somebody who signs out keeps the circuit that is open.
- [x] **Signing in** (`club.rs`, `clubpage.rs`, `tools/club`). The list is the Google Sheet
      the club keeps, and the sheet stays private: Kislap cannot read it (it answers 401 to
      anybody who is not signed in to Google), and does not need to. A script that belongs
      to the sheet (`tools/club/Code.gs`, an Apps Script web app) is asked
      `?id=what was typed` and answers `{"kislap":1,"member":true}` or `false`. It looks in
      the columns whose heading names an e-mail address or an ID number, takes capitals and
      spaces as they come, and compares an ID number by its letters and figures alone.
      Where the script is, Kislap reads from `club.json` at the head of the project on
      GitHub, so the club can move its list, or give the page where one joins, without a
      new Kislap. What is kept is a pass in the settings: what was typed, since when, and
      when the list last said yes. It is looked at again when it is a month old, and holds
      ninety days without the network. **There is no password**: it is a list of names at a
      door, as he asked ("a simple one, just to check if they are in this list"), and
      `tools/club/README.md` says what that is and is not.
      Tried: the arithmetic of the pass; what is typed and what is not taken; every answer
      of the list; a list on this computer that the program asks over the network (unit
      test, and a window test that signs a stranger and a member in and out with mouse and
      keyboard); the script itself, run without Google against a sheet as a form leaves it
      (`node tools/club/check.js`, 19 questions).
- [x] **The home page** (`home.rs`). A person who starts Kislap is no longer put in front of
      the bench with a circuit running. The home page says what Kislap is and who made it
      (the line under the name is the way to the About window), and holds every way in: for
      somebody who is new "Watch it being done" comes first, then a new circuit, a circuit
      of one's own, the circuits opened lately, lessons, practice, the applications, the
      radio bench, six circuits that already work, and the Arcade Club. The house in the top
      bar brings it back; Escape, its cross or anything chosen puts it away. The bench is
      behind it as it was left, with the first circuit there ever was on it. A file that was
      double-clicked opens as before, without the page. In a run that a script works the
      page is asked for with `--home` or `view home`.
- [x] **The PIC programs are Kislap's own** (`assets/pic`, `tools/make_pic.py`). The five
      programs of his laboratory classes are out. In their place: `Blink`, `Count`, `Button`,
      `Blink8` (the same Blink in a project told that its crystal is 8 MHz) and `Count84A`,
      each written for Kislap and built with mikroC as the lessons say it is done. The two
      lessons that named his programs name these, and their six changed steps were spoken
      again.
- [x] **Faults found on the way, each with a test that would have found it:**
      - Names in the Examples menu ran out of their cards ("ESP32: a web page that switches
        a light" was cut off at "switches"). The eleven long names are shorter, a name that
        is still too long would end in three dots, and a test lays every name out in the
        real font and holds it to the room of its card.
      - What an example shows was cut off at the foot of its card where it took three or
        four lines: nineteen of them on an empty canvas. The cards there are as wide as
        those of the menu now, the long ones were shortened, and a test holds every one to
        two lines.
      - The File menu was taller than a screen of 768 dots once four circuits had been
        opened lately, and its last rows could not be reached. It scrolls now, and the test
        of the look opens it with five.
      - The day somebody signed in was written by universal time: at two in the morning in
        Manila it was still yesterday. It is written by the clock on the wall now.
      - A circuit that was started from the home page of a member began with a board of the
        ESP32 family, because that is first in the list; everybody now begins with the LED.
- [x] **The check knows about all of it** (`tools/check.ps1`). New steps: `guest` (every
      page that is not the same for somebody who is not signed in, looked at in four sizes:
      nothing cut off), `club` (the script of the sheet), `ship` (the Kislap that is handed
      out is nobody's until somebody signs in, and does not take `--member`). The tests that
      work the application from outside are built with the feature `club-test`; the Kislap
      that is handed out is built without it, last, and `kislap --version` tells the two
      apart so that the scripts that pack refuse the one for the tests.
- [x] **The package for the Store** (`tools/make_msix.py`, `docs/STORE.md`). With his three
      values, and the capabilities it really uses. **The Store takes no version that begins
      with 0**: Kislap 0.1.5 is the package 1.1.5.0. The screenshots of the listing are
      taken by `tools/make_store_pictures.py` (eight, 1366 by 768), which draws its logos
      too. `docs/STORE.md` has every field of the submission ready to paste.
- [x] **What Kislap keeps and sends is written out** (`docs/PRIVACY.md`): the Store asks
      for the address of such a page for every desktop program. The page of the club and
      the About window lead to it.
- [x] **G2: the project is on GitHub**, as it stands, in one commit. The history before it
      is not there: its older commits held his two sketches and his five PIC programs, and
      described the board of his own project. It is kept beside the project, in one file
      (G2 below says where). The places of other projects on his disk that some tools named
      are in `tools/local.json` now, which git does not keep. `CONTEXT.md`, the working
      notes, is kept beside the project and is not in the repository: it says more about
      him than about Kislap. He decides whether it goes there.

### What waits for him

1. **Open the club's list** (five minutes, `tools/club/README.md`): the script on the sheet,
   its address into `club.json`. Until then "Sign in" says that the club has not opened its
   list yet.
2. **Send Kislap in** (`docs/STORE.md`): the package is `dist\Kislap-1.1.5.0.msix`. Do 1
   first, and put a line for the Store's tester on the list.
3. **`CONTEXT.md` on GitHub, or not?**
4. **The website** still hands out 0.1.0. When the Store has Kislap, its page is the
   download; nothing goes to Netlify until he says so.

### What is not done, said plainly

- The package was not installed on this computer (Windows wants it signed, or Developer
  Mode on): it was made, read back and compared, no more. `docs/STORE.md` says how to try
  it.
- Signing in was tried against a list on this computer and against the script run without
  Google. It was not tried against his sheet, which only he can open.
- None of the stages below (M, W, B, A, E4) was touched in this pass, and the lessons for
  the ESP32 are still to be written and spoken.

## Version 0.1.5, and the two Kislaps (the messages of 7 and 8 December 2026)

What he asked, shortened, in his words: he made a Microsoft developer account ("I am now
an Individual Developer");
which licence to choose on GitHub; "the app should support the use of webservers and
websockets, for users who want to make IoT projects ... if they want to control their circuit
with their own UI"; "don't really give my source codes here, just give them simple examples";
"make the esp32 boot and reset buttons here interactable"; "make sure again nothing gets a
problem on the UI, and the functionalities of everything, make a regular check on these";
"check if we missed any component"; "we need to add the modules people use for learning
projects ... all the motors ... the TT, the N20 ... servo motors, or brushless motors for
drone or plane projects ... import their 3D designs to be used inside a new section for
simulation ... a PCB design section ... SDR ... LoRa ... NRF24L01 ... a walkie talkie"; "this
update should be labelled 0.1.5 ... 0.1.1 is the ver 0.1.0's bug fix only ... this new update
is exclusive for Arcade Club members ... we can create a database for the registered ones";
"fix all of the components to become real world accurate for the PCB design section,
reference KiCad ... also reference LTspice"; "carefully research and plan ... surprise me,
because JIECEP wants to use this as their main app for learning."

### Done in this pass, each tried by a test

- [x] **His own sketches are out of Kislap.** The two sketches of his project came with the
      application for a while. They are gone from the tree; in their place are `esp-motion`
      (one MPU-6050 asked with nothing but `Wire`) and `esp-sine` (a sine wave out of a
      pulsed pin), written for Kislap. What his sketches proved about the chip is kept by a
      test sketch written for the purpose (`crates/kislap-esp/tests/sketches/motion-three`).
      They were cut out of the older commits too, before the push (G2 below).
- [x] **The two buttons of every ESP32 board work** (`esp.rs`, `esplive.rs`, `symbols.rs`,
      `view3d`, `esppanel.rs`). They are on the symbol and on the board in 3D, where the real
      board has them, and are held with the mouse there or under "Its buttons" in the panel.
      BOOT pulls its pin to ground (GPIO 9 on the C3, GPIO 0 on the others): a sketch reads
      it as any button, and on the C3, where the pin is one of the board's, the circuit feels
      it. The other button holds the chip in reset; on the DevKit it pulls the EN pin down,
      and a capacitor there slows the start as it does on the bench (10 µF against 10 kΩ:
      45 ms, measured by the test). **BOOT held while the board is reset makes the chip wait
      for a program**, with the words of its ROM on the serial port, as the real one does:
      Shift on the reset button, or the third button of the panel. A BOOT pin that the
      circuit holds low does the same. New example and sketch: `esp-button`.
      The ESP32-C3 SuperMini now has the three 10 kΩ resistors of its schematic, from
      GPIO 2, 8 and 9 to 3.3 V (`EspBoard::pulls`): a circuit on those pins feels them.
- [x] **WebSockets.** The real library (WebSockets 2.7.2 by Markus Sattler, LGPL 2.1) comes
      with Kislap and runs unchanged on its chip: for that the core got SHA-1 and SHA-256
      (`esp_sha`), base64 (`libb64`, `base64.h`), `READ_PERI_REG` for the random number of
      the hardware, and `WiFiClientSecure` (which compiles, and says why it does not
      connect). New example and sketch: `esp-socket`, a page with a slider that dims an LED
      while a knob and the BOOT button of the board move the page.
- [x] **Every board has an address of the computer to itself.** "Open its page" used to put
      a server on 127.0.0.1 and a port near its own (8080 for 80). A page that then looks
      for the board's other server "at the address I came from, port 81" found nothing. Now
      the board at 10.77.0.11 is at 127.77.0.11 on the computer, every server on its own
      port, and all of them are opened together (`Air::expose`, `home_of`). A server begun
      later, or again after a reset, is opened too. Where the computer does not give the
      address or the port, the old way is the fallback, and the panel says so.
- [x] **Found by a real browser: a page written as a raw string was spoiled.** The making of
      a program from a sketch looks for the first function, to announce the functions before
      it. It took `function show(...)` inside the JavaScript of a page for one, and wrote the
      announcements into the page. `make.rs` now knows raw strings (`R"PAGE( ... )PAGE"`),
      with a test; and the test of the example compares the page as served with the page as
      written, to the letter.
- [x] **The scope shows what happens when it happens.** A slow sweep that had ended was held
      for a whole screen while a trigger was waited for: a pin that fell (a button pressed)
      was not drawn for up to two seconds. A signal that does not repeat now gets its next
      sweep at once (`next_sweep` in `scope.rs`, with a test).
- [x] **Two Kislaps from one code** (`edition.rs`). The workspace is version **0.1.5**: the
      club's, with everything. `--features public` makes the one for everybody, which says
      **0.1.1**: the 45 tiles and the 25 circuits of 0.1.0, by name, and every fix. It does
      not open a circuit that holds a part it does not have. `kislap --public` runs the
      club's build as the other one, for the tests. `tools/make_setup.ps1 -Edition public`
      or `club` packs either; the program says which it is (`kislap --edition`).
      Left in both: the kinds of the passive parts (stage S1). They replaced the small list
      0.1.0 had in the panel, and that list is no longer in the code.
      **Replaced on 8 December by one Kislap with a sign-in** (the section above): the
      feature `public`, `--public`, `--edition` and the version 0.1.1 are gone.
- [x] **The regular check: `tools/check.ps1`.** One command (as it was then; the section
      above has what it does now): both Kislaps compile without a
      warning; every unit test; every step of every lesson looked at; the application worked
      with the mouse (`tests/e2e`); a real browser on the page of a board
      (`tools/browser_check.py`); and the house rule of no long dash. On 8 December: 317 unit
      tests, 114 lessons, 25 window tests, the browser, all well, in eleven minutes.
      `.github/workflows/check.yml` runs the build and the unit tests on GitHub at each push.
- [x] **The yardstick for boards: KiCad's footprints** (`tools/kicad_footprints.py` writes
      `docs/FOOTPRINTS.md`): 58 footprints, with pads, pitch, holes and room, read from the
      KiCad 10 on this computer. What it showed about Kislap as it is: the ESP32 boards have
      their real row distance (15.24 mm and 25.4 mm); the other symbols are drawn for
      reading, not to measure (the Nano's rows are 25.4 mm apart on its symbol and 15.24 mm
      on the board; the pins of the OLED are 5.08 mm apart, not 2.54). So a board cannot be
      made of the present bench: stage B gives every part a footprint of its own.

### What only he can decide

Decided on 8 December, in the order of the list: (1) one Kislap in the Store, with a sign-in
that asks the club's list; (3) out, with examples of Kislap's own in their place; (4) the
page where one joins is the `join` of `club.json`, which he fills in when there is one.
(2) holds as it stands: the list is the club's and never in this repository. (5) is open.

1. **How the club's Kislap reaches the members.** Three ways, which can be combined:
   (a) the Microsoft Store: the public gets 0.1.1, and a *package flight* gives 0.1.5 to a
   *known user group*, a list of up to 10,000 e-mail addresses of Microsoft accounts. The
   list is the database of members; no code is needed, and updates come by themselves.
   (b) the club hands out `Kislap-Club-Setup.exe` from its own page, behind its registration.
   (c) a key of membership in the application, signed, checked without a network: only if
   copies handed on become a problem. Not built.
   The licence lets anybody pass a copy on where no money is made, so (a) and (b) keep the
   club's Kislap to the members in practice, not by law. If it is to be by law, the club's
   edition needs a line of its own in `LICENSE`. A fair rule that keeps his word of 7
   December ("anyone is free to do anything here"): what is the club's today is everybody's when the next one is
   out.
2. **The list of members is personal data** (Republic Act 10173): name and e-mail and no
   more, with consent, kept by the club and never in this repository.
3. **The five PIC programs of his laboratory classes** (`assets/pic`) are still in. Out, as
   his sketches?
4. **The page of the Arcade Club**: its address, for the line in the About window of the
   public Kislap (`edition::MORE_IN_THE_CLUB`) and for the website.
5. **The example sketches** are meant to be copied into a student's own project. A line that
   says so (they may be used freely, CC0) would make that plain.

### G2. Before the first push to GitHub

- [x] He made the repository himself: <https://github.com/JanClyde05/Kislap>, public, empty.
- [x] **Nothing of his own code is on GitHub.** His two project sketches and the five
      programs of his laboratory classes were out of the tree, but still in the older
      commits, which also described the board of his project and named places on his disk.
      Cutting the files out of every commit (`git filter-repo`) was tried, and took the
      files; what the other files of those commits said about them stayed. So the project
      went to GitHub as it stands on 8 December, **in one commit, without the history
      before it**. That history (26 commits) is kept in one file beside the project,
      `backups\history-before-2026-12-08.bundle`: git does not keep that folder, and
      `git clone` of that file brings all of it back. The commit carries the address GitHub
      keeps for him, not his own.
- [x] Pushed, and the check was seen to pass there (G3 further down).

### The Microsoft Store

- The account is made (individual, free since September 2025: `docs/RESEARCH.md`, 5.1).
- [x] He chose "MSIX or PWA app", reserved the name Kislap, and gave the three values of
      "Product identity". They are in `tools/make_msix.py` and in `docs/STORE.md`.
- [x] `tools/make_msix.py` makes the package: `AppxManifest.xml` with those values, the
      capabilities `runFullTrust`, `internetClient` and `privateNetworkClientServer`, the
      file type `.kislap`, the logos in the sizes a package carries (`assets/logo/store`),
      packed with `makeappx.exe` (Windows SDK 10.0.26100 is on this computer) and read back.
      It refuses a Kislap that was built for the tests.
- [x] One Kislap goes in, 0.1.5, as the package 1.1.5.0 (the Store takes no version that
      begins with 0). The plan of a public 0.1.1 with a flight for the club is dropped: the
      sign-in does what the flight would have done, and the list stays the club's own.
- [x] He opened the club's list and sent the package in, on 9 December 2026 at noon:
      Kislap 0.1.9 as the package 1.1.9.0 (`docs/STORE.md`; the section of 0.1.9 at the
      head has what happened on the way). It was not installed on this computer first:
      that needs a certificate that Windows trusts, or Developer Mode.

### The stages that follow (the ledger of parts is `docs/PARTS.md`, section 12)

Each is months of work for one pair of hands. They are written so that every step leaves
something that works and is tried by a test.

**Stage M: things that move.** Motors, what drives them, and what they do to the supply.
- [x] M1 (0.1.8; the section at the head has what was done and how). A DC motor as a unit: the resistance and inductance of its winding and a source
      for what it generates as it turns, with its speed kept beside the solver (torque from
      the current, friction, a load to set, a hand that holds the shaft). The 130 motor, the
      TT gear motor, the N20 by its ratios. The shaft turns in 3D at the speed that was
      reckoned. Tried against the two figures every such motor is sold with: speed with no
      load, current when stalled.
- [x] M2, its bridges (0.1.9; the section at the head has what was done and how). What
      drives them, each a unit from its datasheet: L298N and L293D (what their transistors
      drop), TB6612FNG, DRV8833 and MX1508 (MOSFETs: what little they drop). With
      `analogWrite`, unchanged.
- [ ] M2, the rest: the ULN2003 (with M4), a MOSFET module, a relay module.
- [x] M3 (0.1.9). Servos: SG90, MG90S, MG996R, and the one that turns without end. The
      pulse of 544 to 2400 µs sets the angle; the horn moves at the speed of its datasheet
      and draws its stall current when held. `Servo` (AVR) unchanged.
- [ ] M3, the rest: `ESP32Servo` unchanged (the sketch that comes with Kislap makes its
      pulses with LEDC itself), and the PCA9685 on the two-wire bus.
- [ ] M4. Steppers: 28BYJ-48 with its ULN2003 board (4096 half steps to a turn), NEMA 17
      with A4988 and DRV8825 (STEP and DIR, microsteps, the current limit, steps lost when
      asked for too much). `Stepper` and `AccelStepper` unchanged. His `stepperKeyLCD.c`
      waits for this and for the LCD and the keypad of S3.
- [ ] M5. Brushless: an outrunner by its kV with its ESC (the servo pulse of 1000 to 2000 µs
      and its arming), a propeller by its thrust, a LiPo that sags. Four of them and the
      MPU-6050 are a quadcopter: that needs stage W to be seen flying.
- [ ] M6. **What every robot teaches first: the supply.** The board's regulator limits, the
      chip resets when its 3.3 V sags (the brown-out of the ESP32, with its own line on the
      serial port), a motor on the same battery as the chip. A lesson for it.

**Stage W: the workshop.** His words: "import their 3D designs to be used inside a new
section for simulation of their work with those 3D objects".
- [ ] W1. Bring in a design: STL (both forms), OBJ, 3MF. In millimetres, with a material
      (PLA, PETG, ABS, aluminium) and how full it is printed: its mass, its centre and how
      hard it is to turn are reckoned from the mesh itself. STEP is not read (that needs a
      CAD kernel): every CAD program writes STL or 3MF.
- [ ] W2. A new section beside Schematic and 3D: the workshop. Designs are put down, moved
      and turned; one is fixed to a shaft, a horn or a board (a wheel on a TT motor, an arm
      on a servo) and turns with it. The mass on a shaft is the load the motor of stage M
      feels.
- [ ] W3. Things that drive: two wheels and a castor on a floor (where the robot goes from
      what its wheels do), a line to follow that reflectance sensors see, walls that the
      HC-SR04 hears. Then things that fly: thrust and weight, six degrees of freedom, the
      MPU-6050 feeling what the frame does, so that a flight controller written by a
      student has something to control. Collisions with a ready-made engine (`rapier3d`,
      Apache 2.0) when the simple cases are in.
- [ ] W4. Send it back out: the design with its parts as STL or 3MF for the slicer.

**Stage B: the board.** His words: "a PCB design section, where they now can accurately
layout their design ... reference KiCad".
- [ ] B1. A footprint for every part and every way it is made (with leads, surface mount),
      taken from KiCad's libraries by `tools/kicad_footprints.py`, which then writes the
      data for the program as well, with KiCad's credit and licence at its head
      (`docs/FOOTPRINTS.md` is the first 58). Boards and modules that KiCad does not have
      (the SuperMinis, the DOIT DevKit, GY-521, the OLED) are measured from their own
      drawings.
- [ ] B2. A new section: the board. The parts of the schematic stand on it as footprints,
      with thin lines for every connection that is still to be made. Place, turn, put on
      the other side; the outline of the board; a grid in millimetres and in mils.
- [ ] B3. Tracks by hand on two layers, with widths and vias; then copper areas. The rules
      of a board house checked as one draws (clearance, width, ring, hole), with the usual
      numbers of JLCPCB and PCBWay as the first set.
- [ ] B4. Out: a `.kicad_pcb` that KiCad opens, Gerber and drill files in a zip for the
      board house, the list of parts.
- [ ] B5. What only Kislap can show: the board live. Current in every track as on the
      schematic, what a thin track drops and how warm it gets (IPC-2221), the board in 3D
      with its parts, and the antenna of `pcbant.rs` on the very board it is for.

**Stage A: the air.** His words: "SDR ... LoRa communication, or NRF24L01 projects, or maybe
someone might create a walkie talkie".
- [x] A1. Devices on the four-wire bus of the boards (`SPI`), which today answers 0xFF.
      (0.1.15, on both families of chips. Radios are the only devices on it so far.)
- [x] A2. nRF24L01+: its registers, its two queues, acknowledgement and sending again, six
      pipes, 126 channels, three speeds. `RF24` unchanged. Two boards meet in the air of the
      circuit when channel, address and speed agree, and lose packets as the link of the
      radio bench says they must.
      (0.1.15. `RF24` runs unchanged, and was tried; it is under the GPL, so the sketches
      that come with Kislap use NRFLite. The air of a circuit reckons a link in a way of
      its own, simpler than the radio bench does: the section of 0.1.15 says how.)
- [x] A3. LoRa: SX1276/78 (RFM95W, Ra-02). Spreading factor, bandwidth and coding rate set
      the time in the air and how weak a signal is still heard. `LoRa` and `RadioHead`
      unchanged.
      (0.1.15, for the Ra-02 and the library `LoRa`. `RadioHead` was not tried, and the
      RFM95W has no part number yet.)
- [ ] A4. Radios on a serial port: HC-12, HC-05 with a phone in a window, 433 MHz pairs.
      And a voice: SA818, the module walkie-talkies are built from, with the microphone and
      the speakers of the computer.
- [ ] A5. **An SDR as an instrument**: a window that tunes across the air of the circuit and
      shows its spectrum falling down the screen. Every sender there is in Kislap (Wi-Fi,
      nRF24, LoRa, the radio signal source) is seen and heard as what it is; samples go out
      to a file for GNU Radio, and a file of samples can be a sender. Needs an FFT, which
      the code does not have yet.

**Stage E4: what is left of the ESP32.**
- [ ] Encrypted streams (https, wss, mqtts) by the TLS of the computer itself.
- [ ] `ESPAsyncWebServer` and `AsyncTCP` (he has both installed; most tutorials with a
      WebSocket on port 80 use them): its classes written for Kislap's core.
- [ ] A file system for pages (LittleFS and the `data` folder of a sketch), `ArduinoOTA`,
      `DNSServer` and a portal, mDNS that this computer answers (`panel.local` in the
      browser), Bluetooth LE with a phone in a window (`NimBLE-Arduino`).
- [ ] The registers of the pins (`GPIO.out_w1ts`), the two-wire bus on the scope, sleep and
      waking, the brown-out (with M6).
- [ ] Lessons, spoken, for the buttons, the page, the WebSocket and the broker.

**What is honest to say about "real world accurate, as LTspice is":** LTspice may be used
freely and may not be handed on, neither its models nor anything made of them
(`docs/RESEARCH.md`, 5.4). So it is a yardstick and not a source: a circuit is run in both
and the curves are laid over each other, and the numbers in Kislap come from the makers'
datasheets, as they do now (`library.rs`). LTspice is not on this computer yet.

## No limits: the plan (the 29th and 30th messages, 2026-12-07)

The 29th message asked what is not done and what the limits are: the answer, with what a
search gave for each, is `docs/RESEARCH.md`. The 30th: "this project is open source, anyone
is free to do anything here as long as it is an improvement, fix, and does not break, or
trash the project. Let's use GitHub... let's not stop until we address the not done yet
section, and the limitations. We need those Wi-Fi for IoT here... carefully plan everything
up, and then fix things based on your research. If there are no solutions, let's make some.
The end goal is to make everything work. No limitations."

What follows from it:

- **Free, open to all, never sold.** MIT was proposed first, and he asked what it does (the
  33rd message). Told that it lets anybody sell Kislap, he decided (the 34th): "they should
  not sell Kislap at all cost. It is free." So `LICENSE` is the PolyForm Noncommercial
  License 1.0.0, word for word, with his name in its `Required Notice:` line: anyone may use
  Kislap, change it and hand it on where no money is earned, schools and public bodies
  however they are funded, and nobody may sell it or earn with it without asking him.
  `CONTRIBUTING.md` says what he said: improvements and fixes, nothing that breaks or
  trashes the project, every test passing, no price on anything. What follows from it:
  Kislap is "free, with the source open", not open source as the Open Source Initiative
  means it, so **SignPath's free signing is closed to it**; the free way past the warning
  of Windows is the Microsoft Store (`docs/RESEARCH.md`, 4.2). All the crates it is built
  on allow this (none is under a GPL; `README.md`, "Licences"). The other licence that
  would do is MIT with the Commons Clause, which forbids only the selling and would let a
  company use Kislap at work; changing between the two is one file for as long as nothing
  is public.
- **GitHub.** The project is under git since 7 December (the first commit is the work as it
  stood). GitHub's own tool is in `tools/gh` (not part of the project); he signs in once in
  the browser.
- **The order.** Wi-Fi first, because he named it. Then what a release needs, then the rest,
  each stream below from its first line down. A line is ticked when it is in the program
  **and tried by a test**; each tick is a commit.
- **Honestly:** this list is months of work. It is worked through, not promised for a day.

### Where the work is built
As before: into `target-next`, never over the build he runs. After a file of
`assets/esp/core` changes: `python tools/make_esp.py`.

### E. The ESP32 (stage E1 is in; `docs/PARTS.md`, section 11, is what is wanted)

How a radio is made here (decided from `docs/RESEARCH.md`, 4.5): a sketch is compiled
against Kislap's own Arduino core, so a radio is the Arduino classes, written anew over one
call of the chip (`KISLAP_RADIO`, call 80). Behind the call is **the air** (`kislap-esp`,
`air.rs`): one for a circuit, shared by its boards. It has the Wi-Fi of the place (any name
and password are let in, and it says so), an address for every board, streams and packets
between the boards, a clock that answers offline, and, when the circuit is allowed to reach
outside, the real network of the PC: a board's web page is then at `http://127.0.0.1:PORT`
in the student's own browser, and a sketch reaches real servers. Nothing of it needs a new
dependency.

- [x] **E2, Wi-Fi for IoT** (done on 7 December; 254 tests pass, 24 of them new):
  - [x] the call and the air (`kislap-esp/src/air.rs`, `machine.rs`): station, access
        point, scan, addresses, names (`hostByName`, `name.local`); a call that has to wait
        for the outside puts the sketch to sleep and not the whole program; news (a network
        joined, a frame that came) is an interrupt to the sketch; a turn of `loop` that only
        looks at the radio is still a turn that did nothing (20 s of a web server that waits
        run in 0.4 s). 13 tests of the air by itself.
  - [x] `WiFi`, `WiFiClient`, `WiFiServer`, `WiFiUDP` and the names `Network...` of core 3
        (`assets/esp/core`), after the signatures of the Arduino core 3.3.5 on this computer.
  - [x] `HTTPClient` (GET, POST, PUT, PATCH, headers, pieces, redirects, a login) and
        `WebServer` (routes, arguments, forms, headers, pieces, a login, `{}` in a route).
  - [x] ESP-NOW (`esp_now.h`): both generations of its callbacks are taken; a frame to an
        address nobody has is told as not delivered.
  - [x] the hour: `configTime`, `configTzTime`, `getLocalTime`; a time server by any of the
        usual names is answered inside, from the clock of the computer, also offline.
  - [x] `Preferences`, `EEPROM`, `ESPmDNS`.
  - [x] in the application: the boards of a circuit share an air (`esplive.rs`, `live.rs`);
        "Its radio" in the panel of a board (`esppanel.rs`): the network, the address, its
        servers with **Open its page** (the page opens in the browser of this computer, at
        `127.0.0.1` only), frames of ESP-NOW, bytes; four circuits to open (`esp-web`,
        `esp-mirror`, `esp-now`, `esp-time`), each tried through the circuit by a test.
  - What a sketch may reach outside Kislap is **off until the user ticks it** in that panel
    ("Sketches may reach the internet", "and this computer and its own network"), and is
    remembered (`settings.esp_internet`, `esp_own_network`). Off, a sketch reaches the
    boards of its circuit, the gateway (`http://kislap.test/` with `/time`, `/hello`,
    `/boards`, `/echo`) and the clock.
  - Tried with libraries as they are on this computer: NTPClient and ArduinoJson build and
    run unchanged.
  - Found on the way and put right: the library of the compiler brought everything that
    throwing an error needs into every sketch, Blink too (53 kB had become 91 kB): the core
    now answers for it (`abi.cpp`). A long name of a sketch made the whole panel of a board
    wider than it is, and its texts were cut off at the right. The space between thousands
    ("47 018 turns") was one the faces do not have, and was drawn as an empty box.
  - **Not in E2, and said so in the panel or on the serial port where it matters:** https
    (stage E4); `ESP32_NOW.h` (the classes over ESP-NOW of core 3) and `WiFi.STA` / `WiFi.AP`;
    files sent to a `WebServer` in pieces and pages read from a file system; a network a
    board makes at another address than 192.168.4.1; a router as a part with a name of its
    own (the air can have one: `Air::place`); an end-to-end script that presses "Open its
    page"; lessons.
- [ ] **E3, what is on its buses, and MQTT** (begun on 7 December, after the 34th message,
      "go and continue the update"; 305 unit tests pass, 26 of them new, and 23 window
      tests, one new: `boards_meet_at_a_broker_and_a_display_shows_the_hour` presses the
      button, types into the window of the broker and reads the display, as a user would):
  - [x] **an MQTT broker inside the air** (`kislap-esp/src/broker.rs`, 11 tests of its own):
        MQTT 3.1.1 and 3.1 as Mosquitto speaks them. Clients with a name, a last will, a
        keep-alive (one that is silent for one and a half times its keep-alive is put out and
        its will published, by the clock of its own board); topics with `+` and `#`; retained
        messages; the three qualities of service, each answered as the standard has it;
        sessions that are kept for a client that is away; a second client with the same name
        puts the first out; packets in pieces. It is at `broker.kislap.test`, port 1883 (and
        `mqtt.kislap.test`, and the address of the gateway). **A sketch that names a broker
        outside Kislap** (`test.mosquitto.org`, `192.168.1.100`) is answered by this one for
        as long as the outside is switched off, and the panel says so: a sketch from a
        tutorial runs as it is. With the internet allowed it reaches the real one.
  - [x] **PubSubClient tried: the real one.** `assets/esp/libraries` is new: libraries that
        come with Kislap, other people's work, unchanged, each with its licence
        (PubSubClient 2.8 by Nick O'Leary, MIT). The compiler looks through them before the
        libraries of the Arduino IDE, and a library of the same name there is taken in its
        place (`make.rs`, `library_files.rs`, written by `tools/make_esp.py`). Two sketches
        of the tests (`mqtt-ask`, `mqtt-hear`) go through all of the library on the chip:
        a will, a name and a password, retained, subscribe and unsubscribe, a message of
        500 bytes sent a byte at a time, the pings, being put out for silence, coming back,
        the goodbye. 40 s of a board that only waits for messages run in 1.5 s.
  - [x] **in the application:** the circuit `esp-mqtt` ("two boards and a broker": a button
        on one board publishes, the lamp of the other subscribed, and the light of the first
        follows what the lamp says it is), its two sketches (`esp-mqtt-lamp`,
        `esp-mqtt-switch`), a card "It speaks MQTT" under Its radio, and **the window of the
        broker** (`brokerwin.rs`, "See the broker"): who is connected and what each listens
        to, what is kept for late comers, every message as it goes through (who said it, how
        many heard it, whether it is a last will), and a topic and a message to publish
        oneself. Seen: `docs/pictures/0.1.1/esp-mqtt.png`. In a script: `view broker`,
        `click @broker-message`, `type on`, `key enter`.
  - [x] **the broker opened to this computer**, as a board's web page is: "Open it to this
        computer" in the window of the broker (`Air::open_broker`, `Air::tend`). A program
        on the PC then connects to `127.0.0.1:1883` as the boards do (port 1883 where it is
        free, the next that is where not; this computer only, never its network), and is
        answered also while the circuit is paused. Asked for once, it is open again in every
        circuit that is started after it. Tried by two tests with a stream of the computer,
        and by hand with **paho-mqtt 2.2**, the client most programs use: it was greeted,
        got the retained messages marked as retained, published "on" at quality 1 and "off"
        at quality 2, the lamp of the simulated board obeyed both, and its pings kept it
        connected. MQTT Explorer and Node-RED were not tried: they are not on this computer.
  - [x] **the OLED on an ESP32.** A display that is on no Arduino's A4 and A5 is found by a
        board of this family on whichever two pins it is wired to (`DisplayUnit` in
        `esplive.rs`; the same SSD1306 as the Arduino's, from `kislap-avr`). It answers
        only with its supply, and only when its two wires rest high: the part now has the
        two 4.7 kΩ resistors of the real module from each wire to its VCC (`netlist.rs`).
        Its panel says on which pins of which board it is. **The real Adafruit SSD1306,
        GFX and BusIO come with Kislap** (`assets/esp/libraries`, 79 files, the same bytes
        as their releases on GitHub) and run on the chip unchanged; with nothing of the
        Arduino IDE's libraries in sight the sketch compiles to the same program, byte for
        byte. What that took in the core: the compiler is told `ARDUINO`, `ESP32` and
        `ARDUINO_ARCH_ESP32` before any header, as the Arduino IDE does (Adafruit GFX asked
        for `WProgram.h` without it), and `portOutputRegister` and its kin are there. A
        library of Kislap stands back, whole, when the Arduino IDE has that library itself,
        and a file a library has itself is not looked for in another (`libraries_for` in
        `make.rs`). One circuit to open, `esp-oled`: a clock, the hour of Manila from the
        network in large figures (`docs/pictures/0.1.1/esp-oled.png`); a test reads the
        letters and the bar of the seconds off the picture, point by point.
        **U8g2 tried by hand** (2.35.30, as the Arduino IDE has it on this computer; it
        does not come with Kislap, it is 30 MB of fonts): it compiles in 22 s and draws its
        letters and two discs on the display over the hardware bus. The way to try any
        library so: `espc` makes the program, and the ignored test
        `a_program_named_by_hand_draws_on_the_display` (`KISLAP_TRY_ELF=the.elf`) runs it
        on the display circuit and prints what it said and what it drew. His own library
        for robot eyes (`BotEyes_ByJanClyde_for_OLED_Displays`, on U8g2) was tried too and
        does not compile yet, here as in the Arduino IDE: its header calls
        `getScreenConstraint_X` and `getScreenConstraint_Y`, which it does not have. It is
        his to finish; once it compiles there is a display here to see it on.
  - [ ] **the pins as words of memory.** A library that writes to the registers of the pins
        directly to be fast (the software SPI of Adafruit BusIO, FastLED, a strip of
        WS2812 bit by bit) moves no pin: Kislap's chip has no such registers yet. It says
        so on the serial port, once (`kislap_pin_register` in `wiring.cpp`).
  - [ ] other parts on the two-wire bus of an ESP32 (the motion sensor is there since E1):
        a real-time clock, a BME280, an INA219; and the same bus seen on the scope, which
        shows nothing of it now: a message is handed over whole, not edge by edge.
  - [ ] the four-wire bus (SPI) with a first device.
  - [ ] mDNS beyond a name (`name.local` is found; services are not announced or looked for).
  - [ ] `DNSServer` (for a portal that a phone is sent to when it joins).
  - [ ] lessons of MQTT, written and spoken.
- [ ] **E4, the rest of the internet**: TLS (`WiFiClientSecure`, https) done by the PC for the
      sketch; the `ESPAsyncWebServer` that many tutorials use, as a part of the core.
- [ ] **E5, Bluetooth LE**: `BLEDevice` and its kin between two boards, and to a "phone".
- [ ] **E6, Zigbee** on the C6 and H2: coordinator, router, end device, the light and switch.
- [ ] **E7, the family**: the other boards and chips of the table in `docs/PARTS.md`, 10.2; a
      module from the bare chip.
- [ ] **E8, the compiler for students**: fetch Espressif's RISC-V compiler when it is first
      wanted (`docs/RESEARCH.md`, 4.6); more sketches that come ready.

### G. The project itself
- [x] G1 under git, `.gitignore` and `.gitattributes` right (7 December). A file keeps the
      line ends it has (`* -text`): some are CRLF and some LF, and the sketches that are
      built in must stay byte for byte what they are.
- [x] G2 the repository on GitHub: <https://github.com/JanClyde05/Kislap>, which he made
      himself, public (8 December; the section at the head has how it went there).
- [x] G3 `LICENSE`, `CONTRIBUTING.md`, and a check on GitHub that builds and runs the tests
      for every change, so that a change that breaks is seen before it is taken in.
      The check is `.github/workflows/check.yml` (it was two files that did the same, and
      is one now). **Seen to pass on GitHub on 8 December**, on GitHub's own Windows machine:
      the build, the unit tests, the look as somebody who is not signed in, every lesson,
      and the script of the club's sheet. Two things on the way: the first time it was
      sent, GitHub could not read it (a command that ended in colons: mended, and read by
      a YAML reader since); and GitHub's Actions were out of order for a quarter of an hour
      that night (githubstatus.com), so nothing ran until they were back.
- [x] G4 `README.md` and `CONTEXT.md` brought up to 0.1.5 (8 December).
- [x] G5 the installer as a GitHub release, the website linking to it (no Netlify credits
      for downloads: `docs/RESEARCH.md`, 4.1). Done on 13 December 2026, at his word:
      `tools/publish_installer.py` made the release v0.1.20, and the button of the website
      asks GitHub for the file of the newest release. The website was made again with it.
- [x] G6 "Look for a newer version" in the File menu (`shell.rs`; seen): it says which
      version this is, and opens the website at its download, where the newest is named.
      Kislap itself still never goes on the network for it. Left for the next time the
      website is made: a few lines of script there that read `?have=0.1.1` and say "you
      have the newest" or "0.1.2 is out" (the website waits for his word).
- [ ] G7 signing: the Microsoft Store, with Kislap packed as MSIX (free; the Store signs
      it). SignPath Foundation is closed since the licence forbids selling (the 34th
      message): it signs only what is under an OSI licence. The package is made
      (`dist\Kislap-1.1.6.0.msix`, 8 December); he sends it in (`docs/STORE.md`).
- [ ] G8 the voice out of the executable, so that an update is some 20 MB and not 95. With
      0.1.6 the voice is 138 MB: this matters more with every lesson that is added.
- [ ] G9 "free, never sold" said where people meet Kislap. The About window says it (the
      34th message; seen), and so do the foot of the home page and the listing of the Store
      (8 December). **The licences of what Kislap is built on go with the package of the
      Store** (8 December): `tools/make_notices.py` asks cargo for the crates that are in
      the program (179) and writes each with its licence and the text of that licence, once
      each (112 texts), with those of the type and of the libraries for the boards;
      `tools/make_msix.py` puts that file and `LICENSE` beside the program. Nineteen crates
      carry no licence file of their own: they are named with their licence and where
      they come from. Still to do, each at its time: the website, next to the download;
      the first page of the installer (`tools/setup/kislap.iss`, with `LICENSE` as its
      licence page), and the same notices in the installer.

### P. Parts (`docs/PARTS.md` is the ledger)
- [ ] P2 the rest of S2, with the numbers of `docs/RESEARCH.md`, 4.8.
- [ ] P3 stage S3: logic, converters, the first modules (4.7 has what each says on its
      wire), the LCD, the keypad, the stepper, and with them his `stepperKeyLCD.c`.
- [ ] P4 stage S4 · [ ] P5 stage S5 (KiCad's library) · [ ] P7 stage S7.

### C. The other chips
- [ ] C1 Uno, Pro Mini (the same ATmega328P on other boards), then the Mega 2560.
- [ ] C2 PICs with a clock of their own: 16F628A, 12F675, 16F887; then RC mode from the
      datasheet's table (`docs/RESEARCH.md`, 4.9).
- [ ] C3 the chip of a board run from one of its events to the next (its timers, its
      converter, its buses), not sixteen cycles at a time: it costs half a second of the
      computer for each second of the circuit (0.1.9 measured it).

### S. The simulator
- [ ] S1 a sparse solver beside the dense one, chosen by the size of the circuit. (0.1.9
      took out of the sums what the open pins of a board put in; what is left for a bridge
      on pulses is said in the section of 0.1.9.)
- [x] S2 frequency response (a Bode plot; 0.1.8: `response.rs`) · [ ] S3 a spectrum on the scope (FFT).
- [ ] S4 a sweep of a value, and Monte Carlo over the tolerances that are already there.
- [ ] S5 a second opinion in the tests (ngspice) · [ ] S6 a coil that saturates, a battery
      that runs down, a ceramic capacitor under voltage.
- [ ] S7 a circuit that drives the step to its smallest says so instead of seeming to hang.

### U. The editor and the instruments
- [x] U1 copy, paste, cut, duplicate (0.1.7: `clip.rs`) · [x] U2 net labels (0.1.15) · [ ] U3 wires that reroute.
- [ ] U4 sheets within sheets, a circuit saved as a module · [ ] U5 a breadboard view.
- [ ] U6 scope: cursors (done in 0.1.8), a choice of trigger, X-Y · [ ] U7 a multimeter with probes.
- [ ] U8 a logic analyser that reads I2C, SPI, UART and 1-Wire · [ ] U9 a bench supply with
      a current limit, a second generator.
- [ ] U10 egui and wgpu brought up to date, as a pass of its own.
- [x] **U11, nothing shakes** (the 31st and 32nd messages, 7 December: "this one keeps
      blinking", "fix all jittering text"). What was wrong, and what each was given:
  - The line "Warmest part" came and went, and pushed the panel up and down with it,
    whenever a part warmed and cooled about the mark, as an LED that blinks does. It now
    goes by the warmest a part has been in the last four seconds
    (`PartState::follow_warmth`), and names a part until another is clearly warmer
    (`name_warmest`). "The sources deliver" counts the boards of the ESP32 family too: it
    said 0 W for a circuit that one of them fed.
  - What a part is doing was said as it was at each instant: "Lit" and "Dark: is the loop
    closed?" by turns for an LED that blinks, sixty sentences a second for a diode on
    alternating current. `doing::Steady` follows every part, frame by frame: while what it
    does goes back and forth, the most that it does is said, with "That comes and goes, as
    what drives it changes"; when it stays, what it is doing now.
  - A card kept changing its height with the figures in it. A card, the box of what a
    part is doing and every sentence about the running circuit now keep the height of
    their longest for three seconds (`kept_height`, `live_note`, `live_faint`), and such a
    sentence is written anew four times a second where it changes all the time.
  - Every digit was as wide as it is drawn, a 1 half as wide as a 0, so that a reading
    shook whatever was written after it. The face has a set of figures of one width; the
    ten figures are pointed at it when the fonts are loaded (`theme::with_even_figures`).
  - A reading lost a digit whenever it passed a round value: "6.09", "6.1", "6.11".
    `format_si` now leaves the zeros out only of a value that is exactly what it says, as
    a part's is; `format_reading` never does. In a sentence a reading of three whole
    digits is given the room of the point it lacks (`evened`). The figures of a part and
    of the scope keep room for a minus sign.
  - Also found by the check: the time of the circuit lay under the switch of the views in
    a window 1280 wide (the views now give up their names before the time gives up its
    place); the figure of a slider stood past the edge of the panel; the names of lessons
    were cut short with three dots (they go on to a second line now); the window of what
    an Arduino says grew with every line; the first frame of a panel used the widths of
    the panel before it; the words beside the antenna on the Smith chart ran past the edge
    of the chart in one exercise.
  - The check itself is `crates/kislap-app/src/looks.rs`: the application drawn without a
    window, and every frame read. `CONTRIBUTING.md` says how it is run.
  - What was left of it, done after the 33rd message ("go with the unfinished
    problems"; 279 tests pass, the 22 that open a window too, and every one of the 114
    lessons is played and read):
    - A reading keeps its unit while it swings: 1.20 mA, then "0.85 mA" and "0.00 mA",
      not 850 µA and 0 A, and takes the smaller unit only when it has stayed small for
      three seconds. It keeps the room of its sign for as long after it was last below
      nought. The room of a point goes only to readings that change: the value of a
      part in the same sentence is left as it is (`inspector::settled`).
    - The 3D view and the thermal view are looked at, with a graphics card made without
      a window. The names over the parts and the marks on the scale of the thermal view
      came and went as a part warmed and cooled about the mark, and the names beside
      them made room and closed up: they go by the warmest the part has lately been.
      So does the warning on the drawing, and "overworked" itself.
    - Every circuit, page and bar is looked at on a screen set to 125 and to 150 per
      cent as well. Found there: the pins of the PICkit ran past the edge of the panel.
    - Every lesson is played without a window and read at the end of every step
      (`cargo test --release -p kislap-app looks -- --ignored`, 45 seconds). Found: in a
      lesson of many steps the count of the steps ran into the switch beside it; what
      a configuration bit is set to, what is in front of the infrared pair and "You said
      ..." of a practice problem ran past the edge of the panel; "open end" lay over "no
      other copper in here" on the drawing of a straight antenna.
  - Still as it is, and why: a count that gains a digit (turns of loop, bytes sent)
    widens its line once at 10, 100 and 1000, which is not a shake. A reading of three
    whole digits that changes has a slightly wider gap in front of it. Names on the
    drawing of a circuit that lie over each other are listed and not held against the
    circuit: they are where the parts were put.

### R. The radio bench
- [ ] R1 the board antenna on the bench · [ ] R2 a match of three parts (pi) · [ ] R3
      measured antennas (Touchstone) · [ ] R4 the bench kept in the circuit file.

### L. Lessons, voice, films
- [x] L0 (0.1.6) a shelf of design lessons, 29 more practice problems each with a worked
      lesson, eight more applications; all checked as `docs/LESSONS.md` says. The way to
      five hundred is listed there.
- [ ] L1 lessons for the parts of 0.1.1 and for the ESP32 with its Wi-Fi, written and spoken.
- [ ] L2 the films of the single lessons made again (machine time: hours).
- [ ] L3 a voice in Tagalog (`docs/RESEARCH.md`, 4.12; he hears both first).
- [ ] L4 more of the three books put to use (115 of 683 sections now; 82 before 0.1.6).

### X. Other computers
- [x] X1 the tests run on GitHub's Windows machine (G3; seen on 8 December) · [ ] X2 a build for Linux, then macOS.

## Version 0.1.1: the parts (the 27th message, 2026-12-07)

"The app still lacks a lot of electronics components... all the components should have
pickable variation... all the available modules for Arduino... all of the ESP32 family,
behaving like the real one... all the KiCad components. Make a list of all the components
needed, so we won't lose track. Don't do anything yet in the Netlify webpage."

**The list is `docs/PARTS.md`**: every family, every kind and part number, every module,
every board, the ESP family, KiCad's library, in seven stages (S1 to S7), with what "a part
is in" means. Work from it, stage by stage, and tick it there.

Found before starting, on this computer:
- The ten op-amps (LM358 among them) and the part numbers of diodes and transistors were
  already in 0.1.0, in a small list in the panel that was easy to miss. So the first thing is
  to put the choice of kinds in sight.
- The ESP32 package of the Arduino IDE is installed with its RISC-V compiler
  (`%LOCALAPPDATA%/Arduino15/packages/esp32/tools/esp-rv32`), and 159 Arduino libraries
  (`Documents/Arduino/libraries`): DHT, LiquidCrystal_I2C, RF24, LoRa, MFRC522, TinyGPS++, U8g2,
  Adafruit's, and the owner's own BotEyes.
- KiCad 10 with 22,860 symbols in 223 libraries (`C:/Program Files/KiCad/10.0/share/kicad/symbols`).
- The owner's own parts (a list he keeps): ESP32-S3FH4R2
  chips, AP2112K-3.3, RT9013-33, LTC4054, DW01A, FS8205A, USBLC6-2, AO3401, BC817, SS14, 1N4148W,
  0402 parts, ferrite beads, a 40 MHz crystal, 2450AT18B100E antennas, MPU-6050, SX1278 Ra-02,
  WS2812B, Type-C sockets. His own projects use LoRa, the MPU-6050, GPS, a Wi-Fi portal and
  small displays.

**Nothing goes to Netlify until he says so.**

**Where the work is built:** the owner runs `target/release/kislap.exe` himself, so nothing
is built over it. Work is built into `target-next` (`cargo build --release -p kislap-app
--target-dir target-next`; tests and the end-to-end scripts with the same `--target-dir`).
When 0.1.1 is packed, build into `target` once he has closed the application, or point
`tools/make_setup.ps1` at `target-next`.

### The ESP32 family: stage E1 done (the 28th message, "do this now ... specially for esp32")

How it is built, so that the next session can go on from here:

- **`crates/kislap-esp`**: a 32-bit RISC-V processor (RV32IMAFC, `cpu.rs`), the loader of the
  compiler's ELF files (`elf.rs`), the chip around it (`machine.rs`: clock, pins, PWM, serial,
  timers, interrupts, the two I2C buses, SPI, threads of FreeRTOS, what it remembers), the
  sensors a sketch talks to (`parts.rs`: the MPU-6050 with its buffer, clock and interrupt
  pin), and the making of a program from a sketch (`make.rs`: finds the compiler the Arduino
  IDE installs with its "esp32" boards, turns `.ino` files into C++, finds the libraries the
  sketch names in `Documents/Arduino/libraries`, compiles and links).
- **`assets/esp/core`**: Kislap's own Arduino core for the family, written anew (Arduino.h,
  String, Print, Stream, HardwareSerial, Wire with Wire1, SPI, esp_timer, ESP, FreeRTOS
  names). A sketch asks the chip for everything through `ecall`: the numbers are in
  `kislap_host.h` and in `machine.rs`. After a file is added there, run
  `python tools/make_esp.py` (it rewrites `crates/kislap-esp/src/core_files.rs` and compiles
  the sketches of `assets/esp/sketches` again).
- **A sketch that waits without `delay`** runs its loop for nothing: the machine passes over
  turns of `loop` that do nothing (see `Idle` in `machine.rs`). A sketch that waits on three
  sensors so runs 4 s of the chip in 0.02 s.
- **In the application**: `esp.rs` (the boards: ESP32-S3 SuperMini, ESP32-C3 SuperMini, ESP32
  DevKit V1, each with its pins as the board has them), `PartKind::Esp`, `esplive.rs` (the
  board in the circuit: pins as sources at 3.3 V, the chip held a microsecond after it
  changes a pin, pins a sketch waits on looked at after every step of the solver),
  `esppanel.rs` (its panel: sketch, pins, serial monitor with a line to answer), the motion
  sensor as a unit (`Model::Motion` in `units.rs`, `MotionUnit` in `unitlive.rs`).
- **The sketches that come with Kislap are small ones written for it**
  (`assets/esp/sketches`), each showing one thing: `esp-blink`, `esp-motion` (one MPU-6050
  asked with nothing but `Wire`), `esp-sine` (a sine wave out of a pulsed pin) and those of
  the network. The owner's own project sketches were in for a while and are out again (0.1.5):
  his work is his. What they proved is kept by a test sketch written for the purpose,
  `crates/kislap-esp/tests/sketches/motion-three` (three sensors on two buses, the buffer,
  the interrupt pin, a stream at 100 Hz).
- Tests: `cargo test --release -p kislap-esp --target-dir target-next` (the chip and the
  test sketch on a small bench) and `esplive::tests` in the application (through the circuit).

### Stage S1: done (see "What is in, stage by stage" at the head of `docs/PARTS.md`)
- [x] Kinds of capacitor, resistor and coil in the data (`kinds.rs`, `doc.rs`), with what each
      changes (`netlist.rs`): series resistance, leakage, tolerance, how it fails.
- [x] The choice of kinds in sight (`variety.rs`, `kinds_picker`): a card at the head of the
      panel; the tile says how many kinds; search finds a kind by its name.
- [x] More part numbers: diodes, transistors, MOSFETs, op-amps, LED colours, crystals.
- [x] "Parts as they are bought": tolerance for the whole circuit, off by default.
- [x] How each kind looks in 3D.
- [x] Tests: 112 unit tests and the 21 scripts passed, and the audit of all the lessons with
      that build: 1100 steps, none wrong. Still to do before packing: the words of
      `kind.title()`/`plain()` for the new kinds, lessons for the kinds (spoken at the end of
      the stages).

### Stage S2, the first part: done (see the head of `docs/PARTS.md` for what is in)
- [x] `units.rs`: a catalogue of part numbers (119 in 14 families), what each is to the
      solver (`build`), its facts for the panel, what it is doing in a line (`doing`).
      `unitlive.rs`: what has a memory, looked after beside the solver after every step
      (`Unit::watch`, which may say when it wants the solver to stop). `unitsym.rs`,
      `view3d/units.rs`, `unitpanel.rs`: its symbol, its body, its cards of formulas.
- [x] `kislap-sim`: `DeviceKind::Regulator` (with the limiting that lets Newton's method land
      between "shut" and "at its limit") and `DeviceKind::Coupling`; the same limiting for
      the phototransistor.
- [x] `PartKind::Unit { number, set }`; `netlist.rs` `UnitLink` (the two sides of a
      transformer, a relay and an optocoupler are islands of their own); `live.rs` runs the
      units, keeps what each showed when the circuit is worked out again, and notes the
      most there has been across every transistor (`spans`), by which `app.rs` ends a
      transistor that a coil has kicked.
- [x] `app.rs`: every leg of a unit has its voltage and current; a regulator shuts down hot
      and starts again; a lamp, a fuse and a chip given too much end as they do.
- [x] Sources in fifteen kinds (`variety.rs` `SUPPLIES`); `pick` in a script takes a part
      number (`pick 7812`).
- [x] Six examples on a shelf of their own ("Power, timing and switching").
- [x] Tests: 130 unit tests of the application, 46 of the engine, the 22 scripts.
- [x] The audit of all the lessons with this build: 1100 steps, none wrong.
- [x] The list of kinds, when it is opened, was one row tall: it has a height of its own
      now, and a kind is chosen from it by a click (seen: a 7805 made a 7808).
- [ ] The lessons of these parts: written, spoken, and put in place of the ones they borrow
      now (`tour.rs` `lessons_for_part`, the branches marked "parts of 0.1.1").
- [ ] The rest of S2 (PARTS.md says which): TL431, NE556, RGB and two-colour LEDs, the
      7-segment display, switches that change over, speaker and microphone, more relays,
      audio transformers, TVS and varistor, the resettable fuse, connectors.
- Found on the way: a test that hangs is a solver that takes steps of a tenth of a
  millionth of a millionth of a second: run a test by itself with a time limit
  (`target-next/release/deps/kislap-*.exe NAME --exact`) before running them all.

### Stage S3, after that
Logic (74HC, CD4000) as units with the symbols of their gates; the first modules (the KY
kit, DHT11/22, DS18B20, HC-SR04, MPU6050, ADXL335, LCD 1602, keypad, L298N, SG90); the Uno.
A module is a unit with a protocol: it runs beside the solver as the chips do
(`time`/`listen`/`run`/`apply` in `live.rs`), so that its edges fall where they fall.

## The list (the 21st and 22nd messages)

### A. A lesson must show what it speaks of  [DONE, seen; every lesson checked by `--audit`]
He watched a lesson say "the readings" while *Right now* was scrolled out of sight under
Kisla's room. Every lesson and tutorial: what is mentioned is brought into sight and lit.
- In: `inspector.rs` `note_part` / `parts_noted` (places `now`, `values`, `formulas`, noted
  by every `section()` and `card()` with those titles, scrolled into sight when wanted);
  `tour.rs` `tour_look_closely` (a step that lights `inspector` lights the part of it its
  words are about); `app.rs`, in the right panel, hands the wanted place down and notes them.
- To do: see it (`--tour first --slow`, `tourstep N`, `shot`): the panel scrolls, the light
  is on the readings. Tune the height of the place. Then go through the 51 steps that light
  `inspector` and write the place into the lesson where the guess from the words is wrong
  (`step(say, act, "now")` works: the names are places like any other).
- Then the same for the radio bench (`chain`, `chart`, `readings`), the practice panel
  (`answer`) and the window of a board's program: a test that plays every lesson and fails
  when a step's light is never in sight (extend `every_lesson_can_be_played`).
- "Proper movement, graphics, icons": the light should travel from the last place to the
  next (it jumps now when the panel scrolls), and a small label with an icon should name
  what is lit ("Right now: what the part is doing").
- Done. What was wrong was more than scrolling: a step that clicked a part kept its light on
  the canvas, where the click was, for the whole step. Now the light follows the hands
  only while they work and then goes to what the step names (`tour_ui`, `linger`).
  `inspector.rs`: `PANEL_PARTS` (now, values, formulas, its-program, it-says, its-legs,
  uploading, holds, software, how, to-check), each a heading and what is under it down to
  the next heading; a wanted part is scrolled to the top of the panel. `tour.rs`:
  `tour_look_closely` returns the place and its name; a step may name two parts
  (`values+now`) or the whole panel (`panel`); all 67 steps that lit the panel name their
  part now. `light_caption`: a tag with a sign on the rim of the light.
- `kislap --windowed --audit FOLDER [--tour ID]` (`audit.rs`) plays every lesson in a hurry,
  keeps a picture of every step and writes `audit.json`: what each step meant to light,
  what was lit, and what is wrong (nothing lit, the wrong thing lit, the whole panel in
  place of a part of it, a light too small, something to press that was not found, a
  circuit that cannot be worked out). First whole run: 1045 steps, 111 lessons, 13 wrong,
  all one thing (the answer box of a practice problem lit too small), put right.

### B. The radio bench still confuses  [DONE, seen]
His pictures: the left panel (`radio.rs`, `chain_panel`, about line 1769) and the chart.
- Sort the left panel into three numbered parts with icons: **1 What to do** (the task and
  its goals as ticks), **2 From the radio to the antenna** (the radio, each part, the
  antenna, joined by a line, every card with its sign, its value and six words on what it
  does), **3 Match it** (four buttons with signs and a line under each: do it for me, I
  will do it myself, sizes that are sold, start again). Nothing else in that panel.
- On the chart: a legend that can be folded (the dot is the antenna as the radio sees it;
  the middle is a perfect match; the two dashed circles are the ones to land on; each arrow
  is what one part does), and a name on each arrow in words, not only a sign.
- The right panel (`readings_panel`, about line 2857): group as *How good is the match*
  (SWR, return loss, power lost) and *What it is* (impedance), each with its picture.
- Animations: the dot pulses until a part is added; an added part walks the dot along its
  arc; reaching the middle is celebrated (Kisla: `Event::Matched`, not sent yet).
- Done. Left panel: three numbered parts (`numbered`): 1 What to do (folds away, and then
  says how far along it is), 2 From the radio to the antenna (cards joined by `joint`, a
  line with a light running along it; every part says what it does to the dot, in the
  colour of its arrow), 3 Match it (how it stands in a word; a button with its sign, its
  name and what it does). What does not fit has a bar and "More below"; parts that have
  just been put in are scrolled to and lit for a moment. Chart: the four arrows of
  matching by hand are named in words; the key folds away; a match found is celebrated
  (rings, sparks, "Matched!") and Kisla is told (`Event::Matched`). Right panel: a heading
  over what answers the left side.

### C. The page of lessons needs a scroll indicator  [DONE, seen]
`tour.rs` `watch_page`: a scroll bar that is always there and wide enough to see, a fade and
an arrow at the foot while there is more below, and the shelves as a row of chips at the top
that jump to a shelf and show which one is in sight.
- Done: `shelf_chip` (name, count, a line for how much is watched), `Course::short`,
  the chip of the shelf in sight is the bright one, `scroll::more` at the foot.

### D. The Examples menu does not scroll  [DONE, seen]
`app.rs` about line 1218: 25 rows are taller than the screen. Put them in a scroll area no
taller than the window, under headings (Start, Parts, Boards and chips, Radio...).
- Done: `scroll.rs` (`plain_bar`, `more`), `examples::SHELVES` (seven shelves, a test),
  `App::examples_list`, two cards abreast; the Practice menu scrolls the same way. A menu is
  only 400 points high unless `ui.set_max_height` asks for more.

### E. "kay lowms" in the LDR lesson  [DONE: found, put right, spoken again]
Every `kΩ` in the lessons is sounded as "kilo ohms" (checked in `target/voice/said.txt`),
so it is the voice running the two words together in some recordings. Read
`target/scratch/heard.txt`; then in `tools/make_voice.py` say it as one word with its own
sounds ("kilohms", `kˈɪloʊmz`, through `SOUNDS`) or keep the two words apart, make the
voice again (only what changed is made), and run `tools/check_voice.py` on all of it.
- Found: not `kΩ` at all. The lesson `sensors`, step 1, has the word "kilohms" written
  out, and the voice read it "kye-lohms". `SPOKEN` in `tools/make_voice.py` now says
  "kilo ohms" for it. Then every word of every lesson was sounded alone and in its
  sentence (`target/voice/vocabulary.txt`, 2073 words) and read: also wrong were ATtiny
  ("uh tee tiny"), PICkit ("pie see kit"), MPLAB, IPE, IDE, avrdude, HEX (spelt out),
  TRISB, PORTB, OSC1, IR1, LED1, Schottky ("skotky"), AA ("ah"), mAh, and the A of AC and
  AM (said as the word "a"). All are in `SPOKEN` now; a letter A is written "eigh".
  69 steps in 23 lessons were spoken again.

### F. The box of light round a term of a formula  [DONE, seen in `sensors`; all drawings to be looked through in L]
In the LDR lesson the box does not cover its term and lies over its neighbours. Find how
the box is placed (`figures.rs`: `formula`, and `mathfmt.rs`), make it take the measured
place of the term, and then look at every drawing of every lesson: one sheet of pictures a
lesson (`tourstep N`, `wait 1.6`, `shot`), all 111.
- Found in `sensors`, steps 5 and 6 (`formula_shown`, the lines "with numbers"): the box was
  six units high whatever the line held, and the lines seven apart, so a fraction stood
  out of its box and into the line above. `figures.rs`: `Pen::formula_room` measures a
  line, `stack` places lines by the room each takes, and the box is as tall as its line;
  the same in `working`.

### G. The board antenna deserves more  [DONE, seen; its voice still to be made]
Signs for the three kinds, the trace drawing itself, the standing wave of current and
voltage moving along it, measures with arrows; a lesson on the Antennas shelf that works one
out by hand and then in the window and saves the footprint; its voice; places for a script
to press; an end-to-end script.
- Done: cards with the shape of each kind, chips for the bands with what lives there, the
  trace that draws itself, dots of current that swing most at the feed and not at the open
  end, the end that glows with the voltage, rings of the wave, measures with arrows, a
  small graph of current and voltage along the copper, the sums numbered. Script:
  `antenna open|close|kind trace|meander|f|mhz N|board N`; places `antenna`, `ant-kinds`,
  `ant-bands`, `ant-drawing`, `ant-sums`, `ant-save`, `ant-close`. Lesson `board-antenna`
  (20 steps, Antennas shelf); a window over the work puts the light, the bar and the
  pointer of a lesson one layer higher. `tests/e2e/antenna.script`.

### H. The lessons of a part do not come up when it is clicked  [DONE, seen]
He saw it once and never again: find what shows them and why only once (look for a list of
kinds already offered in `settings.rs` or `app.rs`). Wanted: every time a part is chosen or
put down, its lessons are offered where it is seen. Kisla should offer the first one under
what she says ("Watch: Resistors: kinds and sizes"), every time.
- Found: a part taken from the list was introduced only while nothing was chosen, and the
  part put down before it stayed chosen: so it was shown for the first part and never
  again. Taking a part now lets go of what was chosen (`palette_parts`, `Action::Pick`).
  Kisla offers the first lesson not yet watched under what she says, for twelve seconds,
  every time another part is in hand (`Lab::offer`, `lab_offer` in the dump).

### I. Every part must work when it is put down  [DONE, seen]
A buzzer he put down did nothing. Likely the part from the list is the passive kind, which
is silent on a battery: the one in the list should be the active kind, at a voltage a
battery gives. Then a test for every part of the list: in the smallest circuit that should
make it do something, it does (an LED lights, a buzzer sounds, a meter reads).
- An active buzzer straight across a battery sounded; what did not: one the wrong way
  round, one behind a resistor (it needed 2.2 V), a passive one on a battery. Now it
  starts at 1.5 V (`doc::BUZZER_STARTS`), and every part says in words what it is doing
  and, when that is nothing, why and what to change (`doing.rs`: `doing`, `Mood`), in
  "Right now" and, when something is wrong, at the head of the panel. The test
  `every_part_of_the_list_does_something_in_its_smallest_circuit` builds a circuit for
  each of the 38 parts of the list that the solver runs by itself and checks it.

### J. A closing, as there is an opening  [DONE, seen as stills; `leave` in a script ends the run]
On Exit: the ring closes in on the mark, Kisla waves ("Paalam!"), the spark goes out, the
window closes; a second and a quarter, cut short by a key. `shell.rs` `perform(Leaving::Exit)`
sets a time; `intro.rs` draws it; the window is closed when it is over. Not in a scripted run.
- Done: `outro.rs` (`Outro`, `App::leave`, `begin_closing`, `outro_ui`), sounds `Farewell`
  and `PowerDown`, script commands `closing SECONDS|off` and `leave`. Alt+F4 and the
  taskbar play it too; asked twice, the window goes at once. It follows the setting of the
  opening ("The opening and the closing").

### K. The three books as applications  [DONE, seen; the topics are in `docs/books/07-book-topics.md`]
"Application topics, where we solve a real world engineering problem while learning all
concepts and solving methods along the way." Every chapter and section of Boylestad (17
chapters, 247 sections), Frenzel (22, 117) and Tomasi (26, 306) is in that file.
- **What an application is**: a real thing to make, a brief as an engineer gets it, and
  stages; each stage names the concept, the method of solving, the sections of the books it
  is, the lesson to watch, the circuit or bench to try it on, and a problem to solve.
  `apply.rs`: `Application { id, title, brief, stages }`, `Stage { title, concept, method,
  books: &[(Book, chapter, &[section])], lesson, example, practice }`.
- **Where**: a page like the page of lessons, opened from the top bar ("Apply"), with the
  applications as cards, each with its books; and a second view, **the books**: the three
  books, chapter by chapter and section by section, each section with the stage that covers
  it or, honestly, "not yet". The topics are read from the file at build (`include_str!`).
- **The first ten**, chosen for what Kislap can already run:
  1. A phone charger from the wall: rectifier, filter, regulator (Boylestad 2, 15, B).
  2. A microphone amplifier: bias a transistor, then its gain (Boylestad 3, 4, 5).
  3. A street light that knows when it is dark (Boylestad 4.16, 16.6; the night light).
  4. A thermostat with an op-amp: gain, comparison (Boylestad 10, 11, 13.2, 16.9).
  5. A siren: timers and oscillators (Boylestad 13.4, 14).
  6. A switch for a motor: the MOSFET (Boylestad 6, 7).
  7. How far will my LoRa link reach: decibels, link budget, noise (Frenzel 2-1, 9-5,
     14-3; Tomasi 1-2, 1-7, 14-11, 14-12).
  8. An antenna for my ESP32 board: lines, standing waves, the Smith chart, the board
     antenna (Frenzel 13, 14; Tomasi 12, 15, appendix A).
  9. A radio station in a box: AM and FM (Frenzel 3 to 6; Tomasi 4 to 8).
  10. Sensor readings by radio: bits, baud, keying, errors (Frenzel 7, 10, 11; Tomasi 9, 10).
- Each reuses the lessons, examples and practice problems there are, and what is missing
  for it (a rectifier example, an amplifier example, problems) is written with it. A test:
  every section named exists in the file, every lesson and example named exists.
- Nothing is copied from the books: only the titles of their chapters and sections.
- Done: `apply.rs`. Ten applications, 51 stages: a 5 V supply from the wall, a microphone
  amplifier, a light that comes on at dusk, a fan that starts at 40 °C, an alarm that
  sounds a note, a motor switched from a pin, how far a LoRa link reaches, an antenna for
  an ESP32 board, a radio station and the set that hears it, sensor readings by radio.
  Every number in them was worked out by a script before it was written. The page is
  opened by Apply in the top bar: the applications as cards; one of them with what is
  asked, its stages, and for the open stage the idea, how it is solved, the sums, the
  sections of the books, and what to do in Kislap (a lesson, a circuit, a problem, an
  exercise of the radio bench); stages are ticked as done (`settings.applied`). "The
  three books" lists every chapter and section with what puts it to use: 82 of 683 so far
  (Boylestad 34 of 255, Frenzel 25 of 122, Tomasi 23 of 306), and says so. A stage with
  nothing in Kislap for it says what is lacking (a bridge example, a regulator chip, a
  555, an amplifier example, a lesson on error checks). Lesson `apply` on the first shelf.
  Three tests: the books are read whole; every stage names sections, lessons, examples,
  problems and exercises that exist; what is put to use is counted once.

### L. A full check of everything, when the list is done  [DONE; what was read by eye and what by tool is said below]
"After everything, run a full verification on the functionality and UI, if it works as
intended. Check every line of code for bugs."
- Functionality: every unit test, every end-to-end script, and new ones for what this list
  added (the closing, the menus that scroll, the part that tells why it does nothing, the
  board antenna, the page of applications). Every example opened and run; every practice
  problem opened; every lesson played to its end (the test that plays them all).
- The interface: a picture of every page, menu and window at 1366 by 768 and looked at:
  nothing cut off, nothing over anything else, nothing that cannot be reached by scrolling.
- The code: `cargo clippy --all-targets` read through, the tests run once without
  `--release` (which checks arithmetic for overflow), every `unwrap`, `expect`, index and
  `as` cast in what a user can reach looked at, and what was written in this list read
  again line by line. Say honestly what was read by eye and what by tool.

What was done, on the program that was then packed:
- **By tool.** 174 unit tests with `--release`, and all of them again without it (which
  checks every sum for overflow): they pass. The 21 end-to-end scripts pass. `kislap --audit`
  played all 114 lessons, 1100 steps: nothing wrong in any (a light that was meant and is not
  there, a part of the panel not found, something to press that never came on the screen).
  A check written for it looked at all 707 pictures of drawings for a box of light with
  words across its edge: none (nine pictures were named, all of them gold signal lines
  crossed by a white one, which is how they are drawn). `cargo clippy --all-targets`: no
  errors, 54 remarks about style, read through. Outside the tests there is no `unwrap`, no
  `panic!`, and one `expect`, which stands under the `if` that makes it safe.
- **By eye.** Fifteen pictures of the pages, menus and windows at 1280 by 700 and six at
  1366 by 768 filling the screen; the 27 steps of the presentation; the frames of the film.
  What this list added (`scroll.rs`, `doing.rs`, `outro.rs`, `audit.rs`, `apply.rs`,
  `showcase.rs`, and what changed in `tour.rs`, `pcbant.rs`, `radio.rs`) was read again line
  by line. The older code was not read again line by line: it is covered by the tests, the
  scripts and the audit, and no more than that is claimed.
- **Found and put right on the way:** a press on something that was still being scrolled
  into sight could land beside it (it is pressed now when it has come to rest); what went
  wrong in one circuit stayed written over the next one (it goes with its circuit now); the
  ring between two parts of the film did not hide what it was meant to hide; the TWI
  prescaler of the ATmega (found by clippy, earlier).
- **Cannot be checked here:** how it sounds (levels and what a recogniser hears stand in for
  ears), how it moves (frames stand in for motion), and other computers than this one.

### M. The file to give to others  [DONE: built, installed, started, removed, and on the website]
"Tell me where the downloadable setup file is that I can put on a website that my fellow ECE
can use, and/or just give me the file that I can upload to the gdrive."
- `tools/make_setup.ps1` makes `dist/Kislap-Setup.exe`: build it last, install it silently
  into a scratch folder, start what it installed, uninstall it. Then `tools/make_site.ps1`
  and the deploy, and check that the link on the website gives the same file (its size and
  its SHA-256). Tell him: the path of the file, the link, that it is not signed (SmartScreen:
  "More info", "Run anyway"), and that the same file can go on Google Drive as it is.

Done: `dist/Kislap-Setup.exe`, 90.8 MB. Installed silently into a scratch folder (the
program in it is byte for byte the one that was built), started and operated by a script,
removed again: nothing is left, in the folder or in the list of installed programs. One
thing to know: removed in the very second the program is closed, its file stays behind,
because Windows still holds it; a breath later it goes. `tools/make_site.ps1` writes the
size and the SHA-256 of the file into `site/downloads/info.js`, and the page shows them.

### N. A film that shows the whole application, with Kisla as the guide  [DONE, seen as frames; its sound checked by level and by a recogniser]
"A full video showcase presentation of the application, with Kisla as the main guide. Cool
fluid movements, and amazing animations."
- `film.rs` already makes films of lessons (pictures at a fixed rate, the sound mixed in,
  ffmpeg). The showcase is a film of its own: Kisla large on the screen and speaking, the
  camera moving over the real application (zooming in on what she speaks of, gliding from
  one place to the next), titles that come and go, and between the scenes the ring of the
  opening. Scenes: the opening; who Kisla is; a circuit built and running; the three views
  (schematic, 3D, heat); the oscilloscope; a part that explains itself; the lessons; a board
  and its program; the chips and their programmers; the radio bench and the Smith chart;
  the board antenna; practice; the applications from the books; who made it; the closing.
- Her voice for it is made by `tools/make_voice.py` (a lesson of its own, `showcase`).
- Under ten minutes (he wants them under fifteen for YouTube); 1280 by 720, 30 pictures a
  second; with a title, a description and chapters for YouTube beside it.

Done, and more than was planned: `videos/Kislap - the whole application in five minutes.mp4`,
4 minutes 29 seconds, 1920 by 1080 (the application draws it with twice the dots, `--film-scale
2`, in a window larger than the screen, so that letters stay sharp where the camera is near).
The lesson `showcase` (27 steps) is the film; `showcase.rs` is the presentation: Kisla large,
her words written as she says them, the camera (`camera 1.5 part:LED1 1.8`, a slow creep once
it is there, what it looks at kept above her words), names of parts (`title`), the ring with
sparks (`wipe`), pauses (`beat`, `hold`), a pointer that goes when it has nothing to do, her
leaving, the closing, and a card that says where to get it. `tools/make_showcase.py` films,
joins, writes captions, a thumbnail and `docs/videos/SHOWCASE.md` (title, description,
chapters, tags), and a second file with quiet music under it, made by the tool. A draft at
1280 by 720 (`--draft`) takes three minutes and is what to look at first.

### O. The website made again  [asked in the 25th message: "check how pro app websites make theirs"]
He had seen a box with a thick gold edge down its left side: the mark of a page made in a
hurry. `site/index.html` was written again after looking at how the pages of Linear,
Raycast, Obsidian and Arc are built: one large line and one button; the application itself
in a window, with the film behind a press; five numbers; one idea a section with a large
picture of the application beside it; the smaller things in tiles; Kisla; the shelves as a
list; the download with its version, size and SHA-256; questions; who made it. One accent
colour, thin lines instead of shadows, nothing that moves unless it is reached, and all of
it still when the reader has asked for no motion. The pictures are the application
photographing itself (`tools/make_site_pictures.py`). Looked at as Chrome draws it at 1366
and at 500 wide.

### P. "Paalam" was not said right; and a picture for where the link is shared  [the 26th message]
- The voice ran the two a's into one ("palam"), and with the sign for the catch between them
  it said a t ("patalam"). Written as two words, `pɑ ˈɑːlɑm`, it says pa-A-lam: a recogniser
  hears "Paalam" in it set to Tagalog and "Pa'alam" set to English, in the word alone, in its
  sentence, and in the sound of the film itself. The step was spoken again, the program
  built, the film made again, the installer and the website with it.
- `site/pictures/share.jpg`, 1200 by 630: the name, the line, the application with its LED
  lit, and Kisla in front of it. `og:image` and its width, height and words, and the same for
  Twitter. Facebook keeps the picture it fetched first: its Sharing Debugger has a button to
  fetch again.

## The order

D, C, J, I, H (small, and each is seen at once); A seen and finished; E; F; G; B; K. Then L
(all the tests and the check of everything), N (the film), M (the installer, the website),
`CONTEXT.md`. O and P came while M was being done, and were done with it.
