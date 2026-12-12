# What is tested

This file is written by `python tools/tests_ledger.py`, from the tests cargo lists.
Do not edit it by hand: add the test, run the tool, and commit both. The check fails
when this list is not the tests as they stand, and when one of them was not run.

There are **716 tests** in 13 programs of tests. 38 of them are marked `#[ignore]` because they take minutes or open a window: the check runs those by name, in steps of their own.

## What the check does with them

`tools\check.ps1` runs every test there is, in steps, and at its end asks this ledger
whether any slipped out (`python tools\tests_ledger.py --check target-next\check`):

| step | what it runs | how long |
|---|---|---|
| units | every test that is not marked `#[ignore]`, in all six crates: the simulator, the chips, the sums, the practice problems against the simulator, the look of every page at every size. They are run two to a processor, so that each has a busy computer: a test that counts on a quiet one fails here, and not on the day somebody works at the computer meanwhile | some minutes |
| guest | the pages again as somebody who is not signed in to the Arcade Club | a minute |
| byhand | the sums of the textbook against the bench: 563 sums in 356 small circuits, each worked by hand in the test and measured on the simulator, one line printed for each. The step fails when a sum does not hold, when fewer than 450 are printed, or when `docs/CALCULATIONS.md` is not what was printed. It is in the quick check too | seconds |
| figures | what every circuit that comes with Kislap gives: the 68 circuits of the menu, each left to itself and then watched, with the least, the mean and the most at every wire, 1290 figures. The step fails when a figure is not the figure of `docs/FIGURES.md`, the page of the version before, and no reason for it is written down (`tools/figures_ledger.py`). It is in the quick check too | a minute |
| speed | how fast the chip of a board is: three programs that come with Kislap have to run on it faster than on a real one. It is one test, marked `#[ignore]` and run here by itself, because its answer is about the computer as much as about the chip: among the other tests, on a computer made busy, it failed in ten rounds of twenty-three | seconds |
| laws | the books of every circuit a test ran, counted (`tools/laws_ledger.py`): nothing collected at a node, in a part or inside an amplifier beyond what the solver is allowed, and the power into every part was its heat and what it stores | seconds |
| second | a second opinion: every circuit the units let go of, written down the way SPICE reads one, and ngspice, a program other people wrote, asked about each (`tools/second_opinion.py`). A circuit at rest is asked twice, held where Kislap has it and left to itself; one that still moved is run there from nothing. The step fails when one differs, when a wire that is moved on purpose is not found, or when fewer than 2000 circuits could be held. Where ngspice is not on the computer, as on GitHub, it says so and holds nothing | some minutes |
| lessons | every lesson played and read step by step, side by side; then all of them once more in a row in one application, with the 3D views drawn | eight minutes |
| presses | everything there is to press, pressed, in every place: some 12 000 presses in more than 150 places | a quarter of an hour |
| files | every circuit that comes with Kislap as sixty files with nonsense in them (a number made nought, or less, or beyond all measure, a name that names nothing): opened, drawn and run. The units do four of each | two minutes |
| windows | the application itself in a window, worked with mouse and keyboard by scripts. The windows are made off the edge of the screen and are not the window in front (`--aside`): out of the way of whoever works at the computer, who is then not in theirs | five minutes |
| browser, club, build, ship, words | a real browser at the page of a board; the script of the club's sheet; the build without a warning; what is handed out is nobody's until somebody signs in, and a circuit built in it works; no long dash | a few minutes |
| debug | the unit tests of the solver and of the chips once more, built as a debug build: a sum that overflows, and whatever the code asserts of itself, stops there | some minutes |
| style | what clippy remarks on, held to the count in `tools/clippy-baseline.txt` | a minute |
| docs | what is written against what is there: the version in every place that says it, every link and picture, every tool on its page, the lengths of the listing (`tools/docs_check.py`), and the search itself tried on a link that points at nothing | seconds |
| voice | every recording against the words and the figures of its step, from what a recogniser wrote down (`tools/check_voice.py --check`), and the reading itself tried (`--try`) | seconds |
| deps | the crates Kislap is built from against the list of known holes (`tools/deps_check.py`) | seconds |
| every | this ledger: each test that cargo lists was seen to pass in one of the steps above | seconds |

## What a test of the look holds against a screen

They are in `crates/kislap-app/src/looks.rs`. The application is drawn without a window,
frame after frame, and each frame is read as a list of shapes:

- words cut off at the left or the right of what they are in;
- words cut off at the top or the foot of a card, a button or a box (what scrolls says that
  it scrolls, and cuts a line at its own edge on purpose);
- words drawn over other words;
- a letter no font has, which would be drawn as an empty box;
- a line that jumps, or keeps changing its width, with nobody touching anything;
- a signal that the scope calls now one thing and now another while its circuit only runs:
  every circuit that comes with a probe on it is run and watched for it;
- a click of a script that lands beside where it was aimed because the window changed size
  between the aim and the press: the size is changed at every frame of every click in turn;
- words past the edge of the window;
- a light of a lesson that is not where the lesson means it, and a step that never arrives;
- the name a lesson gives to what it has lit lying on something that is written, or on
  something there is to press;
- something to press that cannot be pressed where it is drawn, because a line of text
  behind it takes the press;
- a press that breaks the application.

A page is read to its foot. The sign that there is more below is pressed until there is no
more; what scrolls without such a sign is turned with the wheel of the mouse until it
stands still, and read at every stop; and the longest pages are also drawn in a window tall
enough for all of them at once.

## What the sums are held to

- Every sum written on a sheet, in a formula, in the solution of a problem or in a stage of
  an application is worked again by the machine (`sums.rs`), and has to come out as it is
  written, to the last figure that is written.
- Every practice problem is built and run in the simulator: its answer by hand has to be
  what the circuit does. So is the twin of it that its worked lesson solves, with the
  numbers of that lesson. A problem in which the circuit is changed is solved by the
  resistor its solution names.
- Every step of every lesson has a recording of exactly its words.
- What the README and `docs/LESSONS.md` say there is of lessons, problems and things to
  design is counted against what there is.
- What a lesson says a driver keeps and a servo takes is read off its sheet and measured
  on the part (`units.rs`).
- The sums of the textbook are held against the bench (`byhand.rs`, since 0.1.16): Ohm's
  law to Thévenin, diodes and rectifiers, the bias and the gain of transistors, RC, RL
  and RLC in time and in frequency, the transformer, the 555, the regulators, and all 29
  types of op-amp. Each circuit is built of the parts of Kislap and run in its
  simulator, each sum is worked by hand in the test, and the two are held together
  within a tolerance that has its reason beside it. `docs/CALCULATIONS.md` lists every
  one as the last run printed it (`python tools/byhand_ledger.py` writes it).

## What no test checks

Said plainly, so that nobody takes a green check for more than it is.

- **Whether a lesson teaches well.** The tests know that every step is played, lit, spoken
  and drawn without a fault, and that its sums are right. Whether the words are the best
  ones is for a person to say.
- **What the voice sounds like.** A recogniser wrote every recording down from the bytes
  that are in the application, and what it wrote has the words and the figures of its
  step (step `voice`). Whether a word is said well, and whether the pace is right, is for
  a listener: nothing here can hear. Five lines in which the recogniser wrote a word that
  sounds the same were passed by reading them (`assets/voice/by_ear.json`).
- **The figures that are drawn by hand** (the water in the pipe, the radar, the Smith
  chart): that they are drawn without words cut off is checked, at every stage. That the
  picture is a good picture is not.
- **Colours, and the picture as a whole.** The tests read shapes and words, not pixels.
  A wrong colour or an ugly spacing is seen by a person, in the pictures
  `kislap --audit FOLDER` takes of every step.
- **Sound out of the speakers.** The effects are made and counted; nothing listens to them.
- **The 3D view where there is no graphics card.** On such a computer (the one that checks
  on GitHub is one) the views show a sentence in place of the board, and the tests of the
  board say that they did not look.
- **A real part on a real bench.** The sums of the textbook are held against the
  simulator (`docs/CALCULATIONS.md`), with every part at the value that is printed on
  it, for three circuits with parts as they are bought, between the worst cases their
  tolerances give, and for parts as they warm, by the figures of their sheets. That a
  real part gives the same on a bench was measured by nobody. `docs/BENCH.md` is the
  sheet for it: fourteen of those circuits, each with what Kislap shows and room for
  what a meter shows, and nobody has filled it in. Another simulator is held against
  Kislap at every check since 0.1.20: ngspice, which other people wrote, solves the 2403
  circuits the tests of the application ran that it has the parts for, and the two agree
  (step `second`; `docs/RESEARCH.md`, 22.1). That is a second program with the same laws
  and no bench, and the op-amp, the regulator and the optocoupler, whose models are
  Kislap's alone, have no second opinion at all.
- **Whether a test would notice a change to the solver, for most of it.** A tool
  changes the solver in one place at a time and runs the tests (`docs/RESEARCH.md`,
  21.4). A first sixteenth of the places it knows (0.1.17) ended with 195 of 199 changes
  noticed, but the tests for what it found were written knowing the sample. So a second
  sixteenth was drawn for 0.1.19, which no test had been written for: 193 of its 206
  changes were noticed at the first run, and that is the fair figure. Of the 13 that
  were not, six are comparisons that take their equal case to the other side, and the
  other seven are noticed now. Then 122 changes were aimed at what 0.1.19 wrote in the
  solver: 105 were noticed at first and ten more by tests written for them. Of the seven
  that are left, six are equal cases that change nothing which can be measured, and one
  is held by a test of the application. For 0.1.20 two sixteenths more were drawn, which
  makes a quarter: 309 of 422 changes were noticed at the first run, 28 were not, and 83
  ran out of time, nearly all of them waiting for one test (`docs/RESEARCH.md`, 22.2).
  And 732 changes were aimed at what the last passes wrote: 629 were noticed at first. Of
  the 68 that were not, 45 are noticed now, three were of a rule that was wrong and is
  replaced, eleven are equal cases, and nine stand on a border that only a figure made
  up bit by bit can stand on (22.3). More than half of the places the tool knows were
  tried by nothing, and the tests of the application were not tried by changes at all.
- **What a circuit gives at a moment nobody wrote down.** The 563 figures of the page of
  sums are held from one run to the next and from one version to the next: one that moves
  has to stand in `tools/sums-moved.txt` with its reason (`docs/RESEARCH.md`, 21.6). Since
  0.1.20 the 68 circuits of the menu are held the same way, wire by wire: the least, the
  mean and the most over a time of its own, 1290 figures in `docs/FIGURES.md` (step
  `figures`). What a wire does between its least and its most, and what a circuit gives
  that somebody draws for himself, is held by the tests of its parts and by nothing else.
- **A test that fails one time in a thousand.** The tests of the solver and of the PIC
  were run a hundred times over, each round on a computer made busy in another way, and
  those of the chip of a board 41 times (`tools/soak.py`; `docs/RESEARCH.md`, 22.4). A
  hundred rounds without a failure say that a test fails less often than about three
  times in a hundred, and no more than that. The tests of the application were not run
  that way: one round of them is ten minutes.
- **Real hardware.** A sketch runs on the chip of Kislap as the compiler made it. That a
  real board does the same is the claim of the simulator, tested against known programs,
  not against a board on the bench.
- **A real radio.** The radios on the four-wire bus are what their sheets say a sketch
  can see of them, and are held to the libraries that drive them: the sketches that come
  with Kislap run as their compiler made them, and one more library was tried by hand.
  That a real nRF24L01+ or a real Ra-02 on the bench answers as Kislap's does at every
  point was not tried, and how far a real one reaches depends on what is not in the sum
  (`docs/RESEARCH.md`, 17: smooth ground of one kind under the usual air, with the curve
  of the earth as Recommendation ITU-R P.526 has it; no hill, no house, no rain).
- **The compilers of others.** The Arduino compiler, mikroC and the compilers of Espressif
  are used when they are installed. The tests do not need them, and do not try them.
- **The list of the Arcade Club on Google.** The script that answers for it is tried
  without Google (`tools/club/check.js`); the sheet itself is the club's to keep.
- **The installer and the Store package.** They are built by scripts and looked at by hand.
- **Windows other than the one it is built on.** Every size and three scales of screen are
  drawn; another version of Windows or another graphics driver is not.
- **Whether a circuit keeps up with the clock.** What each circuit that comes with Kislap
  asks of the solver is counted and held to what it was (`examples.rs`), and so is how
  often the chip of a board is told of the time (`kislap-avr`), because a count is the
  same on every computer. How long a circuit takes on a given computer is not tested: a
  test by the clock on the wall fails when the computer is busy, as the one such test of
  the chip did in ten rounds of twenty-three (`docs/LEARNED.md`, 176). That test asks for
  the chip alone now, at its quickest, in a step of its own while nothing else runs
  (`speed`). On the computer Kislap is
  made on, with other programs running, two of them were a little short of a watch
  when they were last timed (`docs/NEXT.md`, 0.1.10; `docs/LEARNED.md`, 51 to 59).
  `what_this_build_does_with_a_second` (`looks.rs`) prints what a build does with a
  second of the processor, for two builds to be compared by hand; it holds nothing.
- **What Kislap keeps of the computer's memory, and what it takes of the processor
  while nothing moves.** Both were read off the process for 0.1.11, with the numbers
  Windows has for it (`docs/NEXT.md`, 0.1.11). No test reads them: they are looked at
  again before a version goes out.
- **A graphics card that will not start.** Which adapter is taken, and what the notes
  and the windows say, is tested. That Kislap starts itself again without the card, and
  says so when nothing helps, was tried by hand with a card that was made to fail: a
  test cannot break the card of the computer it runs on.
- **A start that really dies.** That a Kislap which is stopped from outside leaves the
  copy of its circuit, and that the next start opens it, is tested with a real window
  (`tests/e2e.rs`), and so is what a start does that finds the mark of one before it.
  That mark is put there by the test. That a Kislap which is gone before its window
  leaves one was tried by hand for 0.1.12, with a build that was made to leave at once:
  a test cannot make the graphics of the computer it runs on break.
- **The Kislap that is handed out, test by test.** The tests run on a build made in
  pieces (the profile `release`); what goes out is built as one piece (`ship`). The
  step `ship` of the check starts that one, sees that it is nobody's, and builds a
  circuit in it with mouse and keyboard. The rest is tried on the other build.

## Never run by the check

- `examples::tests::the_library_rf24_speaks_to_the_same_radio` (kislap-app): a helper for the bench, not a test: it runs the two boards of the radio link with two programs made with the library RF24, which are named by hand in `KISLAP_TRY_RF24`. That library is under the GPL, and no program made with it is kept here. Without that name it has nothing to run.
- `esplive::tests::a_program_named_by_hand_draws_on_the_display` (kislap-app): a helper for the bench, not a test: it runs a compiled sketch that is named by hand in `KISLAP_TRY_ELF` and shows what it draws. Without that name it has nothing to run.
- `looks::tests::what_this_build_does_with_a_second` (kislap-app): a measure for the bench, not a test: it prints what a build of Kislap does with a second of the processor (the solver, a chip, a frame), so that two builds can be compared. It holds nothing against anything, and what it prints depends on the computer.
- `tests::what_an_instruction_costs` (kislap-avr): a measure for the bench, not a test: it prints what an instruction of the ATmega328P costs when it is taken from the table of a program and when it is taken apart each time, turn about, on the programs that come with Kislap. That the two do the same is held by the tests beside it; how long they take depends on the computer.

## Every test, by where it is

### kislap-app: the application itself: every module, and the look of every screen

378 tests.

**about**

- a name becomes a morse tape · _units_
- the creator is named in the package · _units_

**app**

- a part that warms and cools by turns keeps its warmest · _units_
- a person is shown the home page and a script the bench · _units_
- the warmest part is named until another is clearly warmer · _units_

**apply**

- every stage names what there is · _units_
- the books are read whole · _units_
- the three books are put to use · _units_
- what is put to use is counted honestly · _units_

**bands**

- bands read back to the value · _units_
- colour codes match the chart · _units_
- preferred values round up · _units_

**brokerwin**

- a payload is shown as words or as bytes · _units_
- what a client listens to is a sentence · _units_
- what is said under a message names who and how many · _units_

**byhand**

- a 555 and a regulator do what their formulas say · _units_
- a comparator and a trigger switch where reckoned · _units_
- a pic asks a sensor who it is over a bus it makes pin by pin · _units_
- a pic sets the channel of a radio and asks it back over a bus it makes pin by pin · _units_
- a tone comes through as large and as late as reckoned · _units_
- an op amp adds subtracts integrates and clips as reckoned · _units_
- capacitors and coils take the time the sum gives · _units_
- cells give what is reckoned and last about as long · _units_
- diodes drop what the book says and rectifiers give what is reckoned · _units_
- every op amp amplifies by its two resistors · _units_
- every op amp is as fast and swings as far as its sheet says · _units_
- parts as they are bought stay between their worst cases · _units_
- parts drift as they warm by what their sheets say · _units_
- steady currents are what ohm and kirchhoff say · _units_
- the amplifier of the comparison gives what the other program gives · _units_
- transistors switch and are biased as reckoned · _units_

**clip**

- a part is copied pasted and made again with the keys · _units_
- what is copied is the parts and the wires between them · _units_

**club**

- a pass holds for a season and not when it was written by hand · _units_
- only what can be on the list is asked for · _units_
- the list is asked one question and answers yes or no · _units_
- what the club says is read as it is written · _units_

**clubpage**

- a pass that was kept is worth what its age says · _units_
- every answer of the list is said in words · _units_

**doc**

- a document survives saving and loading · _units_
- a label off its tile is called by its own designator and one that is named keeps its name · _units_
- a large source stands what a small one does not · _units_
- a part made as a chip is saved as one and rated by its size · _units_
- chip resistors are marked as they are in the shop · _units_
- designators count up per prefix · _units_
- rotation moves pins clockwise · _units_
- sensors read what their datasheets say · _units_
- wires know which points they touch · _units_

**doing**

- a buzzer that is silent says why · _units_
- a resistor in a circuit that blinks is not said to be left out · _units_
- a transistor says whether it is on · _units_
- an led that is dark says why · _units_
- an op amp says when its supply is wrong · _units_
- every part of the list does something in its smallest circuit · _units_
- figures are taken out of what is said · _units_
- what a part does by turns is said once and stays · _units_
- what a part does is said at once while it stays · _units_

**edition**

- a circuit with a part of the club is told from one without · _units_
- what is open to everybody is named part by part · _units_

**esp**

- every board has a number for every pin and its supply pins · _units_

**esplive**

- a board asks the hour of the computer · _units_
- a board of the family writes the hour on a display on two of its pins · _units_
- a boot pin that the circuit holds low makes the chip wait too · _units_
- a button publishes and the lamp of the other board obeys through the broker · _units_
- a motion sensor is asked with nothing but wire and a light says when it is tilted · _units_
- a page and a board speak over a websocket as things happen · _units_
- a page in the browser switches the led of the board · _units_
- a page turns a servo · _units_
- a pin that is pulsed draws a sine wave behind a resistor and a capacitor · _units_
- a program named by hand draws on the display · _never run: see above_
- a program on this computer switches the lamp through the broker · _units_
- a second board follows the light of the first over the wifi · _units_
- a sensor without its supply or off its bus does not answer · _units_
- blink blinks the board and the led on its pin in turns · _units_
- boot held while the board is reset makes the chip wait for a program · _units_
- the boot button is a button a sketch reads and the circuit feels · _units_
- the buttons of the large board and of the one with a coloured light · _units_
- the other button stops the chip and its sketch starts again when it is let go · _units_
- three sensors on two buses are read through the circuit · _units_
- two boards call and answer by esp now and their leds blink · _units_
- what is on a pin of the board itself is one source with the chip · _units_

**esppanel**

- a count is written with its thousands apart · _units_

**examples**

- a battery taken out at full throttle leaves a controller that is off · _units_
- a display answers a bus that a sketch makes pin by pin · _units_
- a knob is sent by radio and a light follows it · _units_
- a knob is the throttle of a brushless motor · _units_
- a line is sent by lora and a higher spreading factor reaches further · _units_
- a modem a sensor and a display answer a bus that an esp32 makes pin by pin · _units_
- a radio answers a bus that a sketch makes pin by pin · _units_
- a relay a mosfet and a stepper do in their circuits what they are there for · _units_
- a supply that gives way is seen and its cure cures it · _units_
- every example is on one shelf of the menu · _units_
- every example is wired completely and simulates · _units_
- no circuit goes wrong in a good while · _units_
- no example asks more of the solver than it did · _units_
- the blinker blinks · _units_
- the blinker keeps blinking · _units_
- the inverting amplifier inverts and amplifies · _units_
- the library rf24 speaks to the same radio · _never run: see above_
- the name of every example fits its card · _units_
- the radio receives the station it is tuned to · _units_
- what every example shows is said in two lines · _units_

**feedpanel**

- the card says why a board does not run and how often it began again · _units_

**figures**

- the walk on the chart ends in the middle · _units_

**firmware**

- a program survives being written as text · _units_
- every built in sketch loads into the chip · _units_
- every sketch for the esp32 family loads and starts · _units_
- mikroc is found by what it left behind and compiles as its window does · _units_
- the sketches for the small chip and the programs for the pic load into theirs · _units_

**gives**

- a figure is said to its fourth place and to nothing below the floor · _units_
- every circuit that comes with kislap says what it gives · _units_

**heat**

- a 555 is slower warm by what its sheet states both ways of using it · _units_
- a junction drops two millivolts less for every kelvin · _units_
- a regulator moves as its sheet states · _units_
- amplifiers regulators and timers are what their sheets state at 25 · _units_
- an amplifier moves by what its sheet states for a kelvin · _units_
- at the temperature of its sheet a part is what its sheet states · _units_
- capacitors stay within what their class allows · _units_
- resistors and copper move as their makes do · _units_
- transistors move as their sheets draw them · _units_
- zener diodes move as the sheet of the bzx55 allows · _units_

**home**

- everything kisla does on the home page is a film of hers · _units_
- she arrives and then does things of her own · _units_
- she greets by the hour and by name · _units_
- the circuits on the home page are circuits there are · _units_

**icons**

- the icon is a dash a dot and a dash · _units_

**inspector**

- a reading keeps its unit while it swings · _units_
- a reading keeps the room of its sign and values are left alone · _units_
- a reading of three whole digits is given the room of a point · _units_
- a share in whole per cent keeps the room of the figures it had · _units_
- nothing is remembered of a reading that begins at nought · _units_

**kept**

- a circuit that was kept is found again when its kislap is gone and not while it runs · _units_
- a start that left its mark and is gone is counted once and one that still runs is not · _units_
- of two circuits left behind the newest is the one that is found · _units_
- the card stays aside until it is asked for again · _units_
- this program is one that runs and a number nobody has is not · _units_

**kinds**

- a piece is off by the same amount every time and pieces differ · _units_
- the kinds have the numbers their catalogues give · _units_

**laws**

- a supply from the wall keeps its books from the first moment · _units_
- books that are out are not let through · _units_

**library**

- diodes drop what their datasheets say · _units_
- mosfets have the on resistance of their datasheets · _units_
- part numbers are unique and zeners are found by voltage · _units_
- transistors have a sensible base emitter voltage and gain · _units_

**live**

- a chip is programmed through its wires when every frame is cut short · _units_
- a mikroprog supplies the chip itself and speaks as its suite does · _units_
- a pic is programmed in the seat and runs when it is put back · _units_
- a pickit programs a pic where it sits once it supplies it · _units_
- binner turns uneven steps into even samples · _units_
- scope keeps only the newest samples · _units_
- the pickit says so when another chip answers than the one it was told of · _units_

**looks**

- a card that was set aside can be asked for again in the file menu · _units_
- a circuit file with nonsense in it is refused or opened and breaks nothing · _units_
- a circuit is built where it is clicked while the window changes size · _units_
- a circuit that breaks the thread it runs on is started again and it is said · _units_
- a circuit that is not saved is kept against a fault and no longer once it is saved · _units_
- a circuit that was kept is brought back at the next start and it is said · _units_
- a figure that changes legs is no jump · _units_
- a hole in a sentence is told from figures set in columns · _units_
- a line that comes and goes makes the lines under it jump · _units_
- a line that loses and gains a digit wobbles · _units_
- a part stands nothing while its circuit stands still · _units_
- a reading that changes where it stands is no jump · _units_
- a regulator a timer and a comparator fed the wrong way round say so and burn · _units_
- a scroll is told from a change · _units_
- a timer fed three times its supply burns · _units_
- a window that is put away is worked ten times a second unless something is heard or counted · _units_
- an op amp fed the wrong way round says so and burns · _units_
- another kind of a burnt part is a whole one · _units_
- no lesson is spoilt by the one before it · _lessons_
- no sentence in the source has a hole in it · _units_
- no signal is called one thing and another by turns · _units_
- no wire runs through a name in any circuit · _units_
- nothing breaks when anything is pressed · _presses_
- nothing is cut off for somebody who is not signed in · _units_
- nothing is cut off in any lesson · _lessons_
- nothing is cut off on a screen of another scale · _units_
- nothing is cut off on any page · _units_
- nothing jumps or is cut off in any circuit · _units_
- numbers are taken out of a line · _units_
- parts that warm drift while the circuit runs · _units_
- the application draws without a window · _units_
- the bars have room for everything in them · _units_
- the cursors of the oscilloscope read what lies between them · _units_
- the frequency response is put away by escape and by another circuit · _units_
- the frequency response is swept and said · _units_
- the last line coming and going is a jump of the end · _units_
- the names over the board stay where they are · _units_
- the scope keeps calling a sine a sine · _units_
- the strings of a source are read as the compiler reads them · _units_
- what is said of a part too quick to follow stays as it is · _units_
- what switches too fast to follow is read as a meter reads it · _units_
- what this build does with a second · _never run: see above_
- words past the edge are cut and words on words are over · _units_

**mascot**

- a part she has nothing to say about is still a part · _units_
- the calendar is reckoned rightly · _units_

**mathfmt**

- a line of working is read as a formula · _units_

**mishap**

- a fault is read whether it was said in words or made up as it went · _units_
- the note is kept in the folder it is given and the newest replaces the one before · _units_
- the note of a fault says where and what and nothing of the user · _units_
- whoever is told of a fault is told where the note is and that it goes nowhere · _units_

**netlist**

- a capacitor of a real kind has resistance in series and an ideal one has none · _units_
- a ferrite bead lets dc by and stands in the way of what is fast · _units_
- a label on a pin is as good as a wire to it and one in the middle of a wire makes no dot · _units_
- a label that is alone is told of and capital letters count · _units_
- a loop becomes three nets and carries one current · _units_
- crossing wires do not connect but a tee does · _units_
- current splits at a junction · _units_
- missing ground and open pins are reported · _units_
- parts as they are bought are off within their tolerance and a spent tantalum is a short · _units_
- parts that lie about unwired do not stop the circuit · _units_
- the options a test asks for look every matrix through · _units_
- where parts drift as they warm the netlist has them as warm as the room · _units_
- wires that carry one name are one net and the current passes between them · _units_

**outside**

- a test is never asked where to save · _units_
- nothing reaches outside by another way · _units_

**pcbant**

- a quarter wave at 2440 megahertz is what such boards have · _units_
- the copper drawn is as long as the sums say · _units_
- the footprint has its copper its pads and its empty room · _units_

**pinbus**

- a part that takes whole messages is spoken to pin by pin · _units_

**practice**

- answers are read with and without their units · _units_
- every design problem is solved by the resistor its solution names · _units_
- every problem is answered by its circuit as by hand · _units_
- every worked lesson arrives at what its circuit does · _units_

**radio**

- a saved bench comes back and a broken one is mended · _units_
- every lesson says what is true of it · _units_
- matching by hand is coached as it is done on paper · _units_
- numbers are written as people read them · _units_
- the bench takes parts and sizes as a lesson asks for them · _units_
- the bench undoes and redoes · _units_
- the lessons point at the parts they name · _units_

**reading**

- a circuit that stands still or begins again is shown as it is · _units_
- a ripple too small to move the figure much is still averaged · _units_
- a screen that is slow judges by as many frames · _units_
- between what can be followed and what cannot a part stays what it was · _units_
- pulses are read as their mean and the figure stands still · _units_
- the mains are read as their rms · _units_
- what can be followed is shown as it is · _units_

**response**

- a band has two corners and a flat line none · _units_
- a circuit without a generator or a probe says what is missing · _units_
- a resistor and a capacitor are three decibels down where the formula says · _units_
- a sweep is ten frequencies to a decade two decades each way · _units_
- an amplifier is swept at the level its generator is set to · _units_

**rf**

- a dragged dot finds the size that puts it there · _units_
- a grown element ends where the whole one does · _units_
- a link reaches as far as the formula says · _units_
- a whole chain is matched where it should be · _units_
- an antenna is tuned to its frequency · _units_
- an l network matches as in the textbook · _units_
- cable turns and loses as it should · _units_
- every antenna can be matched to every radio · _units_
- parts are rounded to sizes that are made · _units_
- reflections match the textbook · _units_
- sizes and reactances are what the formulas say · _units_
- the ground shortens a long link · _units_

**scope**

- a finished sweep is held for its trigger no longer than it is worth · _units_
- the scale steps are one two five · _units_
- the trigger finds rising crossings only · _units_
- what is read off the cursors is a time a rate and a difference · _units_

**script**

- a click becomes a press and a release on later frames · _units_
- a click follows a place that moves before the button is down · _units_
- a place that does not come to rest does not hold the script · _units_
- a script is read line by line · _units_

**second**

- a circuit at rest is written down as it stands and as it is · _units_
- a circuit that still moves is said to and one that was touched as well · _units_
- what spice has no word for is said in place of the circuit · _units_

**settings**

- settings are kept and the recent list stays short · _units_

**shell**

- a long path keeps its end · _units_
- what the sound plays through keeps its beginning and fits its line · _units_

**showcase**

- what the presentation is asked is understood · _units_

**sketch**

- a picture is painted only where it is lit · _units_
- a sketch keeps every character when it is coloured · _units_

**sound**

- every sound is short quiet and ends in silence · _units_
- sounds are mixed in time and then forgotten · _units_
- speech is read at its own rate and then forgotten · _units_
- the notes of the opening climb and the breath is not heard · _units_
- what is asked for before the speakers are open waits for them · _units_

**sums**

- a side of numbers is worked out · _units_
- a sum that is right passes and one that is wrong is caught · _units_
- every sum that is written is right · _units_

**supply**

- a board of the family runs on its cable on its 5 v pin or not at all · _units_
- a board on its cable takes from its plug what it takes and what its pins give · _units_
- a board with its cable out runs on what the circuit gives it or not at all · _units_
- a pin is no higher than the supply of its board and measures against it · _units_
- a radio on a coin cell stops its chip and the chip says so · _units_
- a supply that gives way stops the chip and it begins its program again · _units_
- every chip of the family has its figures · _units_
- the diode after the plug lets nothing back · _units_
- the regulator of a board drifts with the room as its sheet says · _units_
- the regulator of a board makes its 5 v from vin and needs its headroom · _units_
- the regulator of a board shuts when it is too hot and starts again when it has cooled · _units_
- the two resistors of a pin are the source they stand for · _units_
- what asks more of the 3 3 v of a small board than its regulator passes stops it · _units_

**(the file itself)**

- a real card is taken before the processor and direct3d before the other interfaces · _units_
- direct3d is asked for alone where a real card has it and the others stay where none has · _units_

**theme**

- the figures of the interface are all of one width · _units_
- word space is widened and nothing else · _units_

**tour**

- every lesson can be played · _units_
- every line of every sheet fits its sheet · _units_
- every line of every sheet is written by a step · _units_
- every part and every problem has its lesson · _units_
- the name of what is lit keeps off what is there · _units_
- what is written about the lessons counts what there is · _units_
- words take as long as they are · _units_

**unitlive**

- a share is told in whole per cent and does not flicker between two · _units_
- how much of the time something is on is measured from one coming on to the next · _units_

**units**

- a 555 gives one pulse of the length of its formula · _units_
- a 555 runs at the frequency of its formula · _units_
- a 555 that goes round tells how it divides its time · _units_
- a block of nine volts holds less the harder it is drawn on · _units_
- a brushless motor does what it is sold to do · _units_
- a brushless motor wants its controller and the controller feeds a board · _units_
- a cell fills again only if it is of a kind that is charged · _units_
- a cell gives less and keeps more inside as it empties · _units_
- a cell goes on from what was left when the circuit is changed · _units_
- a cell in a circuit comes back when its load is taken off · _units_
- a cell is as cold as the room where parts drift as they warm · _units_
- a cell on the shelf loses what its kind loses · _units_
- a cell that is spent gives nothing · _units_
- a cell that rests comes back · _units_
- a coil that is switched off kicks and a diode tames it · _units_
- a comparator says which is higher and an open collector needs its resistor · _units_
- a darlington switches an ampere from a pin · _units_
- a dimmer says the same of itself at every look · _units_
- a driver keeps what its datasheet says · _units_
- a driver says what it lacks · _units_
- a driver that is too hot lets go · _units_
- a driver turns a motor both ways brakes it and lets it go · _units_
- a fresh cell under a load stands where the sum says · _units_
- a fuse is a little resistance until it goes · _units_
- a jfet follows shockley · _units_
- a lamp rushes when cold and settles when hot · _units_
- a microphone gives what its sheet says and a clap ends by itself · _units_
- a mosfet on its board that is given pulses says how it divides its time · _units_
- a motor on pulses does not ring after each of them · _units_
- a motor runs at the figures it is sold with · _units_
- a propeller too large for its motor asks for more than it stands · _units_
- a relay on its board is switched by a pin and each kind by its own level · _units_
- a relay pulls in changes over and lets go · _units_
- a servo against its stop takes all it can · _units_
- a servo goes where its pulses say · _units_
- a servo without stops turns as fast as its pulses are far from the middle · _units_
- a speed controller keeps the cells of its battery · _units_
- a speed controller passes power on and keeps none · _units_
- a speed controller waits for zero and stops without pulses · _units_
- a stepper makes one step for every change of its coils and 2038 of them are a turn · _units_
- a stepper that is asked for more than it can follow stands still and says so · _units_
- a stepper whose pins are in the wrong order goes nowhere · _units_
- a thyristor stays on after its gate has gone if enough flows · _units_
- a transformer a bridge and a capacitor make a supply · _units_
- a transformer gives its voltage at its full load and more without · _units_
- a triac fired through a diac dims a lamp · _units_
- a uln2003 switches to ground what a pin asks for and keeps a volt · _units_
- an alkaline cell gives what its handbook draws · _units_
- an optocoupler carries a signal between two circuits that do not touch · _units_
- every regulator holds its voltage and falls out without headroom · _units_
- every unit is something the solver takes · _units_
- pulses on a driver set the speed · _units_
- the catalogue is whole · _units_
- the diodes of a uln2003 take the kick of a coil · _units_
- the irf520 on its board is half open from a pin and the d4184 is a switch · _units_
- the lessons say of a driver and a servo what they do · _units_
- two wires of a brushless motor changed over turn it the other way · _units_

**variety**

- a kind brings what belongs to it · _units_
- a source is one of those that are sold or a bench supply · _units_
- every kind of every part can be chosen and is then the one chosen · _units_

**view3d::antenna**

- every antenna is built and sends where it should · _units_
- lengths are said as people say them · _units_
- patterns are strongest where the books say · _units_

**view3d::mesh**

- see through materials are kept apart · _units_
- solids have normals that point outward · _units_

**view3d::parts**

- a rotated part keeps its pads under its schematic pins · _units_
- every example becomes a scene that sits on its board · _units_
- names are printed clear of the parts and of each other · _units_

**view3d::silk**

- every letter and digit has strokes on the grid · _units_

**voice**

- a recording comes back as it went in · _units_
- every recording kept with the application can be played · _units_
- every step of every lesson is spoken in its own words · _units_

### kislap-avr: the ATmega328P and the ATtiny85

18 tests.

**bypins**

- a byte made pin by pin is the byte and its answer comes bit by bit · _units_
- a message made pin by pin is written answered and ended · _units_
- an address that nothing has is not answered · _units_
- bytes are read pin by pin until the master has enough · _units_

**io**

- a four wire bus made pin by pin reaches the peer and reads its answer · _units_
- a pin that only a peer hangs on is told of and stops nothing · _units_
- a timer says no later than it is when it next does something · _units_
- a timer with a pin says when the pin moves · _units_
- a two wire bus made pin by pin reaches a display · _units_
- what is on the four wire bus is selected given each byte whole and answers in the same beats · _units_

**oled**

- a display shows what a library sends it · _units_

**(the file itself)**

- a program that waits for its last byte to leave goes on · _units_
- a word that is written anew is read anew · _units_
- every program that comes with kislap is on the lists · _units_
- the table runs every program for half a second as reading each word does · _units_
- the table runs every program instruction by instruction as reading each word does · _units_
- what an instruction costs · _never run: see above_
- words that no compiler wrote run the same through the table · _units_

### kislap-avr, tests/firmware.rs: real Arduino programs run on the chip

6 tests.

**(the file itself)**

- a button on a pulled up pin switches the light over · _units_
- a library draws on the display over the two wire bus · _units_
- a voltage is read written out and made into a pulse width · _units_
- blink blinks once a second · _units_
- the chip runs faster than a real one · _speed_
- the timers are told when something is due and not every microsecond · _units_

### kislap-avr, tests/tiny.rs: the ATtiny85 and how it is programmed

6 tests.

**(the file itself)**

- a board with another sketch is no programmer · _units_
- a chip that is not wired does not answer · _units_
- a light breathes on the second timer · _units_
- a new chip is slow until its fuses are set · _units_
- an arduino as isp programs the chip over its wires · _units_
- it still works when the circuit is stepped at odd moments · _units_

### kislap-esp: the ESP32 family

55 tests.

**air**

- a board joins the wifi of the place after a moment and gets an address · _units_
- a board makes a network and another joins it · _units_
- a board that falls silent is put out by the broker and its will is heard · _units_
- a board that is not on a network reaches nothing · _units_
- a broker outside is answered by the one of the air while the outside is shut · _units_
- a chip that starts again has nothing open and its guests are told · _units_
- a place with one name turns away another name and a wrong password · _units_
- a program on this computer speaks to the boards through the broker · _units_
- a server opened to the computer is reached by a real stream · _units_
- dates are written as the calendar has them · _units_
- every board has an address of the computer to itself · _units_
- frames of esp now arrive with who sent them and the sender is told · _units_
- outside is not reached until it is allowed and the board says it asked · _units_
- packets go from board to board and to everyone · _units_
- the gateway answers as a web server and tells the hour · _units_
- the hour is answered as a time server answers it · _units_
- two boards meet at the broker of the air · _units_
- two boards on the same wifi reach each other by a stream · _units_
- which servers are shut out follows what is allowed · _units_

**broker**

- a client that is silent for too long is taken for gone · _units_
- a retained message waits for whoever subscribes and an empty one takes it away · _units_
- a second client with the same name puts the first out · _units_
- a session that was to be kept has its filters and what came meanwhile · _units_
- a will is published when a client goes without a goodbye and not when it says one · _units_
- each quality of service is answered and the lower of the two is delivered · _units_
- filters take topics as the standard says · _units_
- packets may come in pieces and several at once · _units_
- what is not as the standard has it closes the line · _units_
- what is published goes to those who asked for it and to no others · _units_
- what is typed at the bench is published like any other · _units_

**make**

- a library that comes with kislap is found and one of the arduino ide goes before it · _units_
- the functions of a sketch are announced before the first · _units_
- the headers a file names are found · _units_
- what is inside a raw string is no code of the sketch · _units_

**parts**

- it reads gravity on the axis that points up · _units_
- it wakes samples into its buffer and pulses its pin · _units_
- its address follows its address pin and a reset puts it to sleep · _units_

**radios**

- a lora packet is sent and read and at a higher spreading factor far below the noise · _units_
- a packet is sent answered and read · _units_
- an answer that comes after the wait is over is lost · _units_
- an nrf24 answers the bus as the chip does · _units_
- chirps made otherwise are not read and the modem says why · _units_
- how far it reaches goes with its speed · _units_
- how long a lora packet is in the air · _units_
- over flat ground it agrees with the law of the two rays · _units_
- payloads that say their length an answer that carries something and one that asks for none · _units_
- radios stand anywhere on the ground · _units_
- the curve of the earth takes what the recommendation says · _units_
- the earth stops a link that the place would let go on · _units_
- the earth takes nothing near by and never less further out · _units_
- the horizon is no step · _units_
- the lora modem is set up as its library does it · _units_
- two that send at once spoil each other unless one is much the stronger · _units_
- what is taken out of the queue before its first bit is not sent · _units_
- with nobody there it sends again as often as it is set to and gives up · _units_

### kislap-esp, tests/debug.rs: a look at one sketch, for the bench

1 tests.

**(the file itself)**

- debug one · _units_

### kislap-esp, tests/sketches.rs: the sketches that come with Kislap, run as compiled

5 tests.

**(the file itself)**

- a pin that only a peer hangs on is told of and stops nothing · _units_
- a sensor that is not there is said to be missing · _units_
- a sensor that is turned says so and all three stream when asked · _units_
- blink blinks the light of each board · _units_
- three sensors on two buses are found and their rates measured · _units_

### kislap-esp, tests/wifi.rs: Wi-Fi, servers, sockets, MQTT and ESP-NOW

10 tests.

**(the file itself)**

- a board asks the hour and has it in its own zone · _units_
- a board joins asks the gateway and the time server · _units_
- a board makes a network and another finds it joins it and talks to its server · _units_
- a board that waits for messages costs almost nothing to run · _units_
- a button on one board switches the lamp of another through the broker · _units_
- a page switches the light of one board and a second board follows it · _units_
- a server that waits for browsers costs almost nothing to run · _units_
- two boards call and answer each other by esp now and one alone says nobody answers · _units_
- two boards speak mqtt through the broker with the library most sketches use · _units_
- what a sketch keeps is there after a restart · _units_

### kislap-mascot: Kisla: her pictures and her films

15 tests.

**films**

- every picture of every film can be drawn · _units_
- no two films show the same pictures · _units_
- she blinks in a film and a film played once stops · _units_
- there are more than a hundred and no two are named alike · _units_

**mind**

- every whim and every answer is a film that can be shown · _units_
- left alone she finds things to do all over her room · _units_
- most of her films have their turn in her room · _units_
- she comes in says hello and then watches · _units_
- she gives a lesson at her board and speaks while its voice does · _units_
- what happens is answered and a burn is not cut short by a wire · _units_

**room**

- it is darker at night and she is in it · _units_
- the room is painted whole at every hour and from either side · _units_

**(the file itself)**

- she stands on the ground · _units_
- the sprites are as wide as they say · _units_
- turned she is her own mirror image · _units_

### kislap-pic, tests/programs.rs: real PIC programs, and their programming

10 tests.

**(the file itself)**

- a chip that is not wired is not found and does not verify · _units_
- a four wire bus made pin by pin says what its program sends · _units_
- a pickit speaks as mplab ipe does and asks first what the chip is · _units_
- a program built for another crystal runs fast or slow by as much · _units_
- a program for the large chip does not fit the small one · _units_
- a two wire bus made pin by pin says what its program sends · _units_
- blink switches all of port b on and off each second · _units_
- the count shows each number and then goes dark · _units_
- the counter counts and the button stops it · _units_
- the programmer writes a program and reads it back · _units_

### kislap-sim: the circuit simulator

181 tests.

**audit**

- a capacitor is filled in a handful of steps and rightly · _units_
- a capacitor that fills and is emptied at once is no ramp · _units_
- a coil takes its current in a handful of steps and rightly · _units_
- a follower given an edge takes some hundreds of steps and counts those it takes back · _units_
- a junction is held back as spice holds it · _units_
- a longest step of nothing or less is not taken for one · _units_
- a mosfet put in backwards still switches · _units_
- a mosfet the other way round is the same part · _units_
- a mosfet turns into heat what it carries times what it drops · _units_
- a negative number with a fraction keeps its sign · _units_
- a number that ends where its exponent would begin is still read · _units_
- a regulator is switched by what stands between its enable leg and its reference · _units_
- a run to a moment that is reached takes no step · _units_
- a simulator counts the wires of its circuit · _units_
- a simulator of a test that crawls is stopped · _units_
- a simulator of a test that does its work is let be · _units_
- a solver that is given too few tries says how often it did not settle · _units_
- a step that was too long is taken back and counted · _units_
- a trace is read as what it is · _units_
- a trace that does not repeat is still measured · _units_
- an amplifier on too little supply stands between its two stops · _units_
- an amplifier takes its quiescent current and less on a low supply · _units_
- an amplifier that clips is followed at the pace of its signal · _units_
- every waveform is where its formula puts it · _units_
- only a sine that moves asks for small steps · _units_
- the critical voltage of a junction is its formula · _units_
- the longest step can be made shorter while it runs · _units_
- the mosfet is its formula and its slopes are its slopes · _units_
- the order of the pivots is looked for once and counted · _units_
- the step grows by its rule and the count of steps says so · _units_
- what an amplifier has between its inputs shows at its output · _units_

**device**

- a transistor that is off passes only its leak either way round · _units_
- an am signal swings between its envelopes · _units_
- diode matches the shockley equation with series resistance · _units_
- far to the left wright omega is nothing at all · _units_
- led forward voltage is as asked · _units_
- square wave corners are found · _units_
- the mean of a wave is the mean of what it gives · _units_
- the quick way to a diode is the slow way to thirteen figures · _units_
- the slopes of a regulator are those of its currents · _units_
- the two laws of a transistor meet where one hands over to the other · _units_
- zener conducts in reverse near its voltage · _units_

**linalg**

- a matrix as a circuit makes it is solved whatever its size · _units_
- a solver that checks stops at what is outside its shape · _units_
- a solver that does not check goes on · _units_
- an order does not depend on the matrix being given with its nothing · _units_
- an order is kept while the numbers allow it and found again when they do not · _units_
- reports a singular matrix · _units_
- solves a system that needs pivoting · _units_
- something outside the shape is found where it is looked for · _units_

**signal**

- a bump that only touches the band is not counted · _units_
- a crossing is placed on the line between its two samples · _units_
- a loaded sine is not a triangle · _units_
- a ramp carries half its swing · _units_
- a ramp of eight samples to a period is a ramp · _units_
- a ramp that falls and rests at its bottom is still a ramp · _units_
- a ramp that rests at its top is still a ramp · _units_
- a shoulder on the edge of a level is not at the level · _units_
- a signal on any border keeps the name it had · _units_
- a signal that begins after a long rest is measured all the same · _units_
- a sine on the border keeps the name it had · _units_
- a sine with few samples to a period is a sine · _units_
- a slow ramp is a ramp · _units_
- a swing of a tenth of its level is a wave and less is a ripple · _units_
- a swing of a thousandth of the level is a signal and less is none · _units_
- levels that creep are not a ramp · _units_
- measures a sine · _units_
- measures duty · _units_
- one period between two rises is measured · _units_
- recognises the standard shapes · _units_
- rises too close together leave nothing to measure · _units_
- seven in ten steps of a ramp are of a size · _units_
- seventeen samples of twenty at two levels are not yet a wave of two levels · _units_
- steady and ripple · _units_
- three equations are solved with whatever stands beside the diagonal · _units_
- three levels are not a sawtooth · _units_
- what does not come round again is changing · _units_
- whatever the signal the measure holds together · _units_
- with sixteen samples to a period the steps of a triangle have to be even · _units_

**sim::inside**

- a longer step that was taken lets go of half the hold · _units_
- a moment to stop at that is now does not hold the circuit · _units_
- a regulator that falls a little from its corner is stopped there · _units_
- a slope that is a hundredth out is found · _units_
- a solving sets out from where the circuit was heading · _units_
- a step cut short at a moment to stop at leaves the count of calm steps as it was · _units_
- a step grows after half the calm steps asked for when nothing moves · _units_
- a step that cannot be solved is tried again shorter · _units_
- a step whose error is not small ends the count of calm steps · _units_
- a try is held against what stands across the part · _units_
- a try that leaps past the answer is set down half way · _units_
- an op amp says how far its gain node went past its swing · _units_
- an op amp says when its input stage went round its bend · _units_
- an op amp without room to work rests inside whatever feeds it · _units_
- an optocoupler that sets out from nothing has not leapt · _units_
- at the shortest step equations that cannot be solved are an error · _units_
- every part that bends says how far its voltages moved · _units_
- every slope a part writes is the slope of what it writes · _units_
- the books ring when a figure is cooked · _units_
- the books ring when the node inside an amplifier is out · _units_
- the node inside an op amp adds up term by term · _units_
- what a part holds is the sum of what each thing in it stores · _units_

**spice**

- a capacitor across a source is no second source when it is held · _units_
- a circuit that is held has nothing in it that takes time · _units_
- a coil is written with what its wire resists or without · _units_
- a p channel and a pnp are written the other way round · _units_
- a shape is written as it runs here · _units_
- a source that is held gives what it gives at that moment · _units_
- every part both programs know is written as spice reads it · _units_
- every wire leaks to ground as it does here · _units_
- what is written down says what is known of the circuit · _units_
- what spice has no word for is said and nothing is written · _units_

**(the file itself)**

- a circuit drawn in another order stands where it stood · _units_
- a circuit made slower does the same more slowly · _units_
- a circuit of resistors keeps its proportions · _units_
- a circuit turned over stands turned over · _units_
- a coupling steps the voltage down and the current up · _units_
- a fast amplifier stops where a slow one does · _units_
- a gauge reads the mean and the root of the mean square · _units_
- a junction asked for far less comes down in a few tries · _units_
- a moment to stop at that is a hair away is reached without a step · _units_
- a moment to stop at that is a real time away is reached by a step · _units_
- a negative regulator is the same turned round · _units_
- a network of resistors is the same from either end · _units_
- a phototransistor given more light than its resistor lets through settles · _units_
- a potentiometer divides by where its wiper stands · _units_
- a reflective sensor passes current as light comes back · _units_
- a regulator fed through a resistor follows a source that moves · _units_
- a regulator fed through next to nothing gives nothing and is solved · _units_
- a regulator holds its voltage whatever it is given above it · _units_
- a regulator is switched by its enable leg · _units_
- a regulator without headroom drops out and one overloaded limits · _units_
- a rise a hundred times as high is followed in about as many steps · _units_
- a shorted battery delivers its short circuit current · _units_
- a small answer of an amplifier is followed · _units_
- a small capacitance is judged by its charge · _units_
- a small capacitor behind a switch does not send the solver down to nanoseconds · _units_
- a small current in a coil is followed · _units_
- a small regulator that is short of headroom settles too · _units_
- a solving sets out from where the circuit was heading · _units_
- a source that hangs is left out of the equations · _units_
- a step is cut to end where it is told to stop · _units_
- a transformer with its core passes no steady current across · _units_
- amplifier output stops short of the rail · _units_
- amplifier slews at its rated speed · _units_
- an adjustable regulator is set by two resistors · _units_
- an adjustable regulator settles with headroom and without · _units_
- an op amp with too little supply rests inside it · _units_
- an opto that rides on what it feeds passes what its light says · _units_
- an order of the pivots is found once for a circuit that stays as it is · _units_
- astable multivibrator oscillates at the textbook period · _units_
- circuits of coils and capacitors that nobody drew swing as their phasors say · _units_
- circuits that nobody drew stand where the node equations put them · _units_
- contradicting ideal sources are reported · _units_
- diode and resistor operating point · _units_
- every kind of device keeps its books · _units_
- half of what charges a capacitor is lost whatever the resistor · _units_
- half the step is a quarter of the error · _units_
- half wave rectifier charges to the peak · _units_
- inverting amplifier has gain of minus ten · _units_
- led with series resistor · _units_
- mosfet switch turns on and off · _units_
- npn switch saturates · _units_
- parameters can change while running · _units_
- pnp mirrors the npn · _units_
- rc charging follows the exponential · _units_
- rc low pass at its corner frequency · _units_
- rl current rises exponentially · _units_
- series rlc rings at its natural frequency · _units_
- square wave into rc matches the analytic curve · _units_
- the gate of a transistor is judged by its charge · _units_
- the output of an op amp stays inside its supply · _units_
- thermal voltage is room temperature · _units_
- two transistors that change places are not a thousand solvings each time · _units_
- voltage divider · _units_
- what a coil held is the heat of what it is left to · _units_
- what a winding leaves behind when it lets go is not followed · _units_

**units**

- a reading at the edge of nothing is still a reading · _units_
- a reading keeps its three digits · _units_
- a sign is part of a figure only at its head · _units_
- formats common values · _units_
- parses what people type · _units_

### options: 

1 tests.

**(the file itself)**

- the options of a test ask for every matrix to be looked through · _units_

### kislap-app, tests/e2e.rs: the application worked from outside, with mouse and keyboard, in a window

30 tests.

**(the file itself)**

- a circuit can be built with mouse and keyboard · _windows_
- a kislap that is stopped from outside has its circuit again at the next start · _windows_
- a lesson to watch builds a circuit by itself · _windows_
- a light sensor switches an led and a chip runs hotter · _windows_
- a member signs in once and everything opens · _windows_
- a practice problem has a lesson that works one like it · _windows_
- a practice problem is predicted and then checked by the circuit · _windows_
- a press on the top bar leaves the watch page · _windows_
- a saved circuit opens again and runs · _windows_
- a start that died before its window sets the graphics card aside · _windows_
- a wire by its name joins and a radio is carried while the circuit runs · _windows_
- a wrong answer is told so · _windows_
- an antenna is matched on the radio bench · _windows_
- an led without a resistor burns out · _windows_
- boards meet at a broker and a display shows the hour · _windows_
- kislap opens on its home page and every way in is there · _windows_
- leaving plays the closing and then the window goes · _windows_
- somebody who is not signed in has what the first kislap had · _windows_
- switches probes and views respond · _windows_
- the about window names the creator · _windows_
- the board antenna is worked out and saved for kicad · _windows_
- the examples menu scrolls and a part taken is introduced every time · _windows_
- the lessons end where their words say · _windows_
- the page of applications opens an application and the books · _windows_
- the parts of several devices work in the application · _windows_
- the radio bench is matched by hand and seen in space · _windows_
- the two buttons of a board are pressed with the mouse · _windows_
- the watch page plays the lesson that is clicked · _windows_
- the wheel turns a potentiometer · _windows_
- unsaved work is asked about before it is replaced · _windows_
