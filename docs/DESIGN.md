# The look of Kislap

How the application is meant to look and move, and why. Read it before adding a panel, a
button, a colour or an animation. The values themselves live in
`crates/kislap-app/src/theme.rs` and the icons in `crates/kislap-app/src/icons.rs`; this file
says what they are for.

## Where it comes from

The owner's own applications set the language: RAMS (zinc black, white type, one emerald
accent, Plus Jakarta Sans with JetBrains Mono, a logo that is the name in Morse code) and VIBE
(a logo that is a resonance peak). Both have a mark that means something and almost no
decoration. Kislap follows them, with amber in place of emerald: the colour of a spark.

The rules below were taken from the interface skills in the owner's RAMS project
(`.agents\skills\`: `frontend-design`, `baseline-ui`, `emil-design-eng`, `userinterface-wiki`),
which were read in full, and applied to a desktop application instead of a web page. The same
skills, and others of the kind, are free on GitHub; see the end.

## Rules

1. **The circuit is the picture.** Surfaces are neutral and nearly black so that the wires,
   the scope trace and the board are what the eye goes to.
2. **One accent.** Amber marks what is selected and the dot of the mark, and nothing else.
3. **Colour means something.** Outside the accent, colour is data: the voltage of a wire, a
   scope channel, a temperature, an error. Never colour for variety.
4. **Nothing glows unless it gives off light.** LEDs, the scope beam and the pulses on the
   traces shine. Buttons, cards and warnings do not. No gradients as decoration.
5. **Surfaces, not outlines.** A control is told from its background by being a step lighter.
   A line is drawn only where it separates two things.
6. **Written as sentences.** Labels are in sentence case, never in capitals. Words are for
   someone who has never held a resistor: "Limits how much current flows", not "Passive
   two-terminal component".
7. **Always say what to do next.** The bar at the bottom names the next step for the tool in
   use, with keys drawn as keys. An empty canvas offers circuits that already work.
8. **Numbers line up.** Every reading is in the mono face, so that digits do not jump as
   they change. A reading keeps its three digits whatever it is ("9.00 V"); a value is
   written as on the part ("9 V"); who writes a figure says which it is. **And a figure
   can be read.** What changes faster than it can be followed is not shown as it is at
   the end of each frame, sixty other figures a second: it is shown as a meter shows it,
   by its mean or, where it swings about nothing, its RMS, written anew five times a
   second, and the word over it says which (`reading.rs`).
9. **Motion is an answer.** Something moves because the user did something, it starts fast
   and settles, and it is over in a fifth of a second. Nothing moves by itself to be looked
   at. One moment is staged: the parts rising out of the board when the 3D view opens.
   **And one place is alive: the home page** (the owner's word, 8 December 2026: "it looks
   bland ... lacks icons, graphics, cool animations and idle animations, and animations of
   Kisla"). It is the door, and what is alive in Kislap is alive there: a circuit runs,
   with its current going round and its LED lit; Kisla arrives, greets, does things of her
   own, and takes up what goes with the door the pointer is on; the drawing of each door
   does one small thing over and over. Three rules keep it from being noise. What is
   written never moves: only what is drawn does. Everything that moves is something Kislap
   really does (current, light, a wave leaving an antenna, Kisla), never an ornament. And
   the one accent stays the one accent.
10. **If it can be a picture, draw it.** A resistor's colour bands are shown on a resistor.
    An example is listed with the symbol of its main part. Icons are drawn in code as
    vectors; there are no icon files and no icon font.

## Colour

| Name in `theme.rs` | Value | For |
|---|---|---|
| `CANVAS` | `#09090B` | The drawing area, the scope screen, fields: the darkest surface |
| `PANEL` | `#111113` | Panels around the canvas |
| `PANEL_RAISED` | `#1C1C1F` | What sits on a panel: tiles, cards, buttons |
| `PANEL_HOVER` | `#27272A` | The same under the pointer, and the chosen item of a switch |
| `TEXT` / `TEXT_DIM` / `TEXT_FAINT` | `#EDEDEF` `#A1A1AA` `#63636B` | Text, labels, what may be ignored |
| `GOLD` | `#FFB224` | The accent (amber): selection and the dot of the mark |
| `GREEN` | `#10B981` | Running and well |
| `ORANGE` / `RED` | `#F97316` `#EF4444` | Overworked, and failed |
| `BLUE` | `#60A5FA` | What a tool is about to do: a wire being drawn, a part about to be placed |
| `CHANNELS` | yellow, sky, pink, green | Scope channels 1 to 4, as on a bench oscilloscope |

Wires go from grey at 0 V through amber to red at the highest voltage, and to blue below
zero. Temperatures use the ironbow scale of thermal cameras, in the panel as in the 3D view.

Translucent colours are made with `theme::with_alpha`, never with
`Color32::from_rgba_unmultiplied`: in this version of egui the latter mixes as light adds up,
and a tint asked for at 10 % comes out near 35 %.

## Type

- **Plus Jakarta Sans** for words: regular for running text, medium for labels and buttons,
  semibold and bold for headings and names.
- **JetBrains Mono** for numbers and keys.
- Sizes: 11.5 to 13 for text, 14.5 for a reading, 17 to 23 for headings. Running text has
  its lines set apart (`line_height` 17 to 18).
- Plus Jakarta Sans has a word space of 0.17 em, which at these sizes ran words together.
  `theme.rs` widens it to 0.28 em in the copy of the font it loads; the files in
  `assets/fonts` are untouched.

## Layout

Spacing is in steps of four. Corners are 7 on controls, 9 to 10 on tiles and cards. The left
panel is 216 wide, the right 300, the scope 214 high, the top bar 48 and the hint bar 30. A
scroll bar is a slim handle in a gutter beside what it scrolls and covers nothing.

## Icons and pictures

`icons::paint` draws each icon in a box twenty units wide with one stroke weight (1.55). A
tool a beginner must find has its word beside the icon (Select, Wire, Probe; the three
views). Other buttons are an icon with a tooltip that says what it does and its key.

`symbols::thumbnail` draws any part's schematic symbol small: in the palette, in the header
of the panel on the right, and beside each example.

## Motion

| What | How | Time |
|---|---|---|
| Button under the pointer, pressed | surface fades in; shrinks by about 3 % | 0.14 s, 0.08 s |
| Tool switch, view switch | the lighter patch slides to the chosen one | 0.16 s |
| A part put down | comes in 9 % large and faint, settles | 0.18 s |
| A wire drawn | shines white, fades | 0.4 s |
| A circuit opened | fades in over the grid | 0.22 s |
| The panel on the right turning to another part | contents fade in | 0.16 s |
| A message | rises ten points as it appears | 0.2 s |
| Opening the 3D view | the camera glides down from the schematic's view while the parts rise out of the board, left to right, each with a little overshoot | 0.85 s |
| The mark, when the window opens and in the About window | keyed in as Morse: dash, dot, dash | 0.66 s |
| The About window | fades in over a dimmed screen | 0.16 s |
| The creator's name in the About window | keyed in letter by letter from a tape of Morse, each letter with its tick | 2 s |
| A path on the Smith chart, when the parts change | drawn part by part from the antenna to the radio; the gold ring walks at its tip | 0.3 s and 0.3 s a part |
| Power on the radio bench | gold dots go out along the line, red ones come back, as many as come back; arcs leave the antenna | always |
| The light of a lesson | glides from one part of the screen to the next; the rest is dimmed by a third | 0.3 s |
| The pointer of a lesson | glides to where it clicks; a ring opens where it clicked; a key it presses is shown as a key | 0.9 s, 0.5 s, 1.3 s |
| The board of a lesson | the application steps back into the dark and a drawing stands in front of it; what is new in the drawing comes in while it is being said | 0.3 s, 0.7 s |
| A line on the sheet of a worked problem | written in from the left with a small light where the writing has got to; the lines before it grow dim, the answer is amber | 0.7 s |
| A card on the Watch page | its drawing is still, and moves while the pointer is on it | at once |
| The box of light at the board | a rounded box grows round the piece being spoken of (a term of a formula, a row of a table, one of a row of kinds); two lights run round its edge | 0.35 s, then always |
| Matching by hand on the Smith chart | four arrows leave the dot along the two circles it can ride, each with the sign of the part that makes that move; a light runs out along each | always |
| Opening the radio bench in 3D | the camera swings in while the parts rise; then the cloud grows and the first wave sets out | 1.1 s, then 0.8 s |
| The wave of the 3D bench | crests leave the antenna one wavelength apart, higher and brighter where it sends more | always |

While a script drives the application, and so in every test, the real mouse is ignored.

### The two staged moments

Everything above answers the user. Two things play by themselves, and are the only two:

- **The opening**, once when the application starts: motes of light gather in the dark to
  one point; the mark is keyed into it as Morse and heard; with the last dash the spark
  jumps and a circuit draws itself across the whole screen from the two ends of the mark,
  with traces that turn their corners and end in pads, chips and LEDs that light. A second,
  fainter circuit draws itself behind the first, and both come slowly nearer, the near one
  faster, which gives the picture depth. Current runs along the traces, the name comes up
  with a glint passing over it, then the credit. On the way out the words go first; then a
  ring of light widens from the mark and wipes the circuit away, the application is inside
  the ring, and the mark flies to its place in the top bar on a curve, with a tail of light.
  The owner asked twice for more, and both times to keep the flight to the corner. The 3D
  view is made ready before any of it, while the screen is still dark: that work stops
  everything for a second, and used to swallow the first second of the opening. Any key or
  click skips it; the File menu switches it off.
- **A lesson to watch**, when the user asks for one. It has two places. At the **board**, a
  drawing that moves explains one idea as plainly as it can be drawn: water in a pipe for
  current, a flap for a diode, a tap for a transistor, a lever for an op-amp, a heavy wheel
  for a coil, a wave that bounces for a mismatch, the Smith chart built up from a line of
  resistances. Then, in the **application**, the same thing happens for real: the lesson
  operates the application, a light goes to what is being talked about, and the pointer
  shows what is clicked. A bar at the bottom carries the words, what has been said in white
  and what is to come in grey. It holds on `Space` and stops on `Esc`, a step can be said
  once more, and a switch makes it wait after every step for those who want their own pace.
  While it plays only its own bar answers to the mouse, so that nothing is knocked over by
  accident. When it is over the bar stays for a while and offers the next lesson.

At the board, four drawings are made from what a lesson says and need no drawing code of
their own: a **formula** (large, with the numbers put in below it line by line), a **row of
kinds** (three or four things side by side, each with a small picture, a name and three
short lines), a **table** and a **working** (a sum, a line at a time). In each, the piece
being spoken of gets the box of light: this is the "pointing" the owner asked for, and the
rule is that the voice never says "this" without the box being on it.

A lesson for a practice problem is a third kind: the problem's twin, the same circuit with
other numbers, is worked out on a **sheet** that stands on the left, over the parts nobody
needs while watching. Each thing said writes one line on it; the light is on the part the
line is about; the circuit is dark, as the problem will be, until the working is done; then
it is switched on and the panel on the right shows the number the sheet arrived at. Working,
circuit and proof stand side by side. Then the problem itself opens, with its own numbers.

### How fast a lesson goes

The owner found the first lessons too fast. The voice now speaks at 0.92 of its own speed.
The hands of a lesson do nothing until the voice has said what they are about to do (a third
of the way into its words, and never before 1.3 s), the pointer takes 0.9 s to get anywhere,
and a step ends 1.5 s after its last word. A lesson is short, one to two and a half minutes,
and says one thing in a step.

### Where the lessons are found

The Watch button is the one button of the top bar with a sign on it, the triangle for
playing: it is where somebody who is lost should go. It opens a page, not a menu: ten
shelves, in the order a course would take them, and on each shelf a card for every lesson
with its drawing, its length, its number on the shelf, what it shows, and a tick once it
has been watched. The first lesson that has not been watched is offered at the top of the
page. A press anywhere else in the top bar closes the page and does what was pressed.

Lessons are also listed wherever they answer a question the user is about to have: beside a
part that is selected or about to be placed (the first as a card, the rest as rows, with
ticks), beside an example, beside a practice problem (one that works a problem like it out,
and one about the idea behind it), on the radio bench (for the exercise, for the antenna,
and as small buttons beside the words SWR, return loss and decibels), and on an empty
canvas.

## Sound and voice

Sounds are made in code, short and quiet, and each belongs to something the user did: a part
put down, a wire joined, a switch thrown, a part deleted, a probe, a wrong answer and a right
one, a save, the change from one view to another, a part burning out. One button in the top
bar switches them all off. Nothing plays music and nothing loops. The opening has its own,
in the order of what is seen: the mark in Morse; a spark when it is struck; a hum that rises
as the circuit draws itself; one note for every trace that reaches its end, each a step
higher on a scale of five notes to the octave, so that the circuit is heard joining itself
up (a chip adds a click, an LED a tick); the same from the circuit behind, lower and softer;
a shimmer as the light passes over the name; and a chime when the application is there.
(There was a sweep; the owner did not like it. The first version of the notes was only for
chips, fell under the hum, and left two seconds of nothing in the middle: it was measured,
not heard, which is how it was found.)

The voice of the lessons is a recording, made ahead of time (`tools/make_voice.py`), one for
every step, so that the words on the bar and the words spoken are always the same words. It
is the voice of the owner's RAMS video (Kokoro, `af_heart`), and it says the name the Tagalog
way: kis-LAP. A lesson without sound is complete without it: the words are all on the bar.
Units are said as words (kilo ohms, milliamps, microamps), and a formula is said as a
sentence while the sheet or the board shows it as a formula.

Sound goes where Windows sends sound at that moment, and the speaker button says where that
is. A film of a lesson begins with a card that carries its name and ends with one that
carries the credit.

## The radio bench

The same rules, on another subject. The chart is the only large thing on the screen. The
antenna is a white dot and what the radio sees a gold ring: the one accent, on the one thing
that matters. It opens showing little: the chart, the parts, numbered things to do and the
answer. Everything else is behind one switch, because the first version showed it all at once
and the owner found it confusing. Every part has a colour of its own, the same on its card at the left, on its
path on the chart and on its bead in the picture of the power at the right; those colours are
data and appear nowhere else. Green is "good enough" (the ring of SWR 2, the verdict), red is
what comes back. The key beside the chart shows a sample of each thing next to its name
instead of describing it.

Matching by hand adds two colours, and they are also data: pale blue for what a part in
series does (it rides a circle of resistance) and violet for what a part to ground does (a
circle of conductance). The two circles to land on are dashed in those colours, the buttons
of the parts are drawn in them, and so are z and y beside the chart. The advice is one
headline and two sentences, and it does the sum only for the step the user has reached.

In 3D the bench keeps to gold and red: gold for power going out, for the cloud and for the
wave; red for what comes back. Labels hang over the things and say what a student would ask
(how long to cut it, what the cable costs). The picture says of itself that it is not to
scale.

## The mark

A dash, a dot, a dash.

- It is **K in Morse code**.
- It is **two contacts with a spark between them**, which is what *kislap* means.
- It is **a wire with a junction on it**.

The dot is the only coloured thing in it. In the application it is lit while the circuit is
live.

A dash is three dots long and the gaps are one, as Morse has them: nine units wide, one
high. Beside the name, the bars are a fifth as thick as the capital K is tall, and the gap to
the name is half that height. The icon is the same mark made heavier with shorter dashes, on
a dark rounded square, so that it reads at sixteen pixels.

| File | What |
|---|---|
| `assets/logo/kislap-mark.svg`, `kislap-mark-dark.svg` | The mark alone, for dark and for light backgrounds |
| `assets/logo/kislap-logo.svg`, `kislap-logo-dark.svg` | Mark and name; the letters are outlines, no font is needed |
| `assets/logo/kislap-icon.svg`, `kislap-icon.png`, `kislap.ico` | The icon; the `.ico` is built into the executable |
| `docs/pictures/logo.png` | A sheet showing all of it |

`python tools/make_logo.py` draws every one of them again (it needs Pillow).

Do not stretch the mark, recolour the dot, put the dashes closer or further than one unit, or
set the name in another face.

## Credit

Kislap was created by Jan Clyde Talosig for the students of JIECEP - CSU, and says so. He
asked for this; it stays, whoever works on the application later.

| Where | What it says |
|---|---|
| The opening, each time the application starts | "Created by Jan Clyde Talosig", under the name |
| The About window (click the name in the top bar) | His name keyed in from Morse, "for the students of JIECEP - CSU, 2026", and the way to reach him: a button and a square code to his Facebook page |
| The foot of an empty canvas | "Created by Jan Clyde Talosig for the students of JIECEP - CSU" |
| The properties of `kislap.exe`, under Details | Company and copyright lines with his name |
| `README.md`, the logo sheet, the description inside every SVG | The same credit |

The name is written once, as `authors` in the workspace's `Cargo.toml`
(`crates/kislap-app/src/about.rs` and `build.rs` read it from there), and once in
`tools/make_logo.py`. A unit test and an end-to-end test fail if it goes missing.

The credit is quiet: his name in white, the words around it in grey, no badge and no colour.

## Before adding something

- Could a word, a number or an existing control do it instead?
- Is its colour a meaning that is already in the table above?
- Does it have a border? Take it off and see whether anything is lost.
- Does it move? Then what did the user do to cause it, and is it over in 0.2 s?
- Would a first-year student know what it is called and what it is for?
- Take a picture (`--screenshot`) and look at it at full size before calling it done.

## Skills of this kind, free on GitHub

Found by a search on 2026-12-05. The licences are as the search reported them; check the
repository before copying anything out of one.

| Repository | What it is | Licence |
|---|---|---|
| [anthropics/skills](https://github.com/anthropics/skills) (`frontend-design`) | Design direction and a floor for quality | Apache 2.0 |
| [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | A design vocabulary and audits | Apache 2.0 |
| [leonxlnx/taste-skill](https://github.com/leonxlnx/taste-skill) | Taste for high-end interfaces | MIT |
| [emilkowalski/skills](https://github.com/emilkowalski/skills) | Animation and design engineering | MIT |
| [jakubkrehel/make-interfaces-feel-better](https://github.com/jakubkrehel/make-interfaces-feel-better) | Details of motion and type | MIT |
| [vercel-labs/agent-skills](https://github.com/vercel-labs/agent-skills) (`web-design-guidelines`) | Interface guidelines to audit against | MIT |
| [raphaelsalaja/userinterface-wiki](https://github.com/raphaelsalaja/userinterface-wiki) | Review rules for interfaces | MIT |
| [ibelick/ui-skills](https://github.com/ibelick/ui-skills) (`baseline-ui`) | A baseline that prevents generic output | MIT |

They are written for web pages. What carries over to a desktop application is in the rules
above; what does not (CSS, Tailwind, browser behaviour) was left out.
