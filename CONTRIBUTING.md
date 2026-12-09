# Working on Kislap

Kislap is free, and how it is made is open to all. Its creator, Jan Clyde Talosig, put the
rules in two sentences: anyone is free to do anything here as long as it is an improvement
or a fix, and does not break or trash the project; and Kislap is not to be sold, at any
cost. This page says what that means in practice.

## The licence, in short

`LICENSE` is the PolyForm Noncommercial License 1.0.0. You may use Kislap, change it and
hand it on, changed or not, for any purpose that earns no money. You may not sell it, a
changed copy of it or a program built on it, and you may not use it to earn money in any
other way; ask the creator if you need to. A school, a university or another public body
may use it however it is funded. Every copy carries `LICENSE` with its line
`Required Notice:`, which keeps the creator's name on it.

What you send in is offered to everybody under the same licence, and you say by sending it
that it is yours to give. The creator may also put it out with Kislap in other ways that
cost nothing, such as the Microsoft Store.

## What is welcome

- A fix for something that is wrong, with a test that fails without it, and a few lines
  in `docs/LEARNED.md`: what was wrong, how it was found, and the rule taken from it.
- A part, a module, a board, a lesson, an example: `docs/PARTS.md` is the list of what is
  wanted and `docs/NEXT.md` the order it is worked in. A part is in when it has a symbol, a
  body in 3D, a model, its panel and a test (`docs/PARTS.md`, section 0).
- Anything from the list of `docs/NEXT.md`. Say in an issue what you are taking, so that two
  people do not do the same thing.

## What is not

- A change that breaks a test, or takes one away to get past it.
- Work copied from a place whose licence does not allow it: the libraries of LTspice or
  Multisim, problems out of a textbook, repair guides. Kislap's own words, drawings and
  numbers are written for it.
- Taking the creator's name out of the application. The licence asks for it to stay.
- Anything that puts a price on Kislap: a paid copy, a paid feature, an advertisement.

## Before you send a change

```
powershell -ExecutionPolicy Bypass -File tools\check.ps1
```

That is the regular check, all of it in one command: every unit test passes, every page is
looked at as somebody sees it who is not signed in to the Arcade Club, every step of every
lesson is looked at, alone and with all the lessons in a row, everything there is to press
is pressed, the application is worked with the mouse, a real browser opens the page of a
board, the script of the club's sheet answers as it should, the Kislap that is handed out
compiles without a warning and builds a circuit that works, nothing that is written has a
long dash in it, and at the end every test that cargo lists is looked for in what was
printed: one that was not run fails the check. It takes about 45 minutes and opens windows.
`-Quick` leaves out what needs a window; `-Only lessons,windows` runs the steps that are
named. By hand it is:

```
cargo build --release -p kislap-app
cargo test --release --workspace
cargo test --release -p kislap-app --features club-test --test e2e -- --ignored --test-threads 1
```

The first build takes some minutes; later ones a minute or two. `tools/README.md` says
what every tool is for, and `tools\tidy.ps1` frees what building leaves behind, which
grows by gigabytes a day. The last line opens windows: it
operates the application as a user would, with a Kislap that is signed in to the Arcade Club
by an option of its command line (`--features club-test`; the one that is handed out has no
such option). **A part, a circuit or a tile that is new is the club's**: what is open to
everybody is named part by part in `crates/kislap-app/src/edition.rs`, and nothing gets to
be open without being written there. What is the club's is shown to everybody, with a lock.
After a file of `assets/esp/core`, a library of
`assets/esp/libraries` or a sketch of `assets/esp/sketches` has changed, run
`python tools/make_esp.py` (it needs the Arduino IDE with its "esp32" boards). After the
words of a lesson have changed, the voice has to be made again: `tools/make_voice.py` says
how.

## The look is tested too

Among the tests of `kislap-app` are those of `src/looks.rs`. They draw the application
without a window, frame after frame while each of the circuits that come with it runs, and
read what is on every frame: nothing may jump up and down, no line may keep changing its
width, no words may be cut off at an edge or lie over other words, and no letter may be
missing from the fonts. They look at every circuit with nothing selected and with each of
its parts selected, at every practice problem, every lesson of the radio bench and every
page, at the bars in windows of four widths, at all of these on a screen set to 125 and to
150 per cent, and at the 3D view and the thermal view where the computer has a graphics
card. A change to a panel that makes a line come and go, or lets a number push what follows
it about, fails them. The second line plays every lesson and reads each of its steps, plays
them all once more in a row, and presses everything there is to press. `docs/TESTS.md`
lists every test and says what no test checks; it is written by
`python tools/tests_ledger.py`, which is run after a test is added. A lesson, a practice
problem or an application that is new is held to what `docs/LESSONS.md` says, and that
file tells how one is added.

```
cargo test --release -p kislap-app looks
cargo test --release -p kislap-app looks -- --ignored
```

With `KISLAP_LOOKS=NAME` only the circuit of that name is looked at (`all` for every one)
and what is merely worth a look is listed too; `KISLAP_LOOKS_SECONDS` is how long each is
watched; `KISLAP_LOOKS_SHOW="rc, C1 selected"` writes that panel out line by line. In the
tests everybody is signed in to the Arcade Club; with `KISLAP_GUEST=1` nobody is, and the
test whose name ends in `not_signed_in` looks at what such a person sees. When you
write a sentence that holds a reading of the running circuit, use `live_note` or
`live_faint` in place of `note` and `faint`, and `format_reading` for the reading itself.

## How it is written

- Words in the application are plain sentences for a beginner: what a thing does for the
  user, no capitals for effect, no jargon without its meaning. `docs/DESIGN.md` has the rest.
- Comments say what the code does and why, in the same plain way.
- A file keeps the line ends it has. Nothing in `target`, `dist`, `store/upload` or `videos`
  is kept in the repository.
- Data of any size that is built into the program is a `static`, not a `const`: a `const`
  is written out anew wherever it is named (`docs/LEARNED.md`, 65).

## Where to ask

Open an issue on GitHub, or write to the creator through the page named in the About window
of the application.
