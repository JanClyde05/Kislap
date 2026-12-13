# What was learned: mistakes, and what went well

Kept so that the same mistake is not made twice, and so that what worked is done again on
purpose. Every entry of the first part says what went wrong, how it was found, what was
changed, and the rule that is taken from it. The newest are at the top. Add to this file
in the same commit as the fix: a mistake that is only mended is made again.

## Mistakes

### 0.1.6, 8 December 2026: the tests that were missing

The owner asked for "a whole test on every functionality, every UI, every lesson, every
animation", and that "no check slips out". There were 331 tests and they all passed. The
work of this version was to find out what they did not look at. Each entry below is a
fault that was in Kislap while every test was green.

**1. The hint of every practice problem was cut off after its first forty letters.**
Since practice problems exist. A label that stands beside something else in a row is one
line, however long it is: egui wraps a label only in a column. The hint stands beside a
small lamp, so it ran out of the panel. No test showed a problem with its hint open, and
no test pressed "Give me a hint".
*Found by* adding every state of a problem (hint showing, answered rightly, answered
wrongly) to the pages that are looked at. *Mended* by telling that label to wrap.
*Rule:* a state is a screen. A page is not looked at until every state it can be in has
been: with its hint, after an answer, with a list open.

![The hint, as it was](pictures/learned/hint-cut-off.png)

**2. The menu of practice problems drew its list over the line above it.** "0 of 14
solved" and "Start here: Ohm's law" stood on top of each other. The height of the menu was
set after its first line had been put in, and egui then begins again at the top. The File
menu and the menu of examples were among the pages looked at; the Practice menu and the
Radio menu were not: nobody had given their names a place a test could press.
*Found by* the test that presses everything, on its first run, in its first place.
*Mended* by setting the height first. Both menus are pages now.
*Rule:* what a list of things to check leaves out is not checked, and nothing says so.
Build the list from what there is (every menu the bar has), not by hand.

**3. "More below" could not be pressed where a line of text lay under it.** The sign is
painted over what scrolls. A line of text can be selected with the mouse, so it takes
presses too, and of two things under the pointer egui gives the press to the one behind
when that one is thin and less than half as thick as the one in front (so that the handle
at the edge of a window can be found). A line of text is 15 points, the sign was 30. On
the page of lessons the sign lies over cards and worked; in the window of the broker it
lay over text, and its upper half did nothing.
*Found by* the look tests pressing the sign to read a page to its foot, instead of only
checking that the sign is drawn. In the window of the broker the press did nothing, 400
times. *Mended* by making the place that takes the press 20 points tall.
*Rule:* a thing to press is tested by pressing it. That it is drawn says nothing.

**4. A page was only looked at as it opens.** On the page of lessons the title "What
capacitors are used for, and how to choose one" ran out of its card, four screens down.
What is scrolled out of sight is not drawn, and what is not drawn cannot be read. The
fault was seen by chance, when a lesson scrolled the page to that card while another test
was reading.
*Mended:* titles take a second line and the cards of a row are as tall as the tallest.
Every page is now read to its foot (the sign that there is more is pressed until there is
no more), and drawn once in a window tall enough for all of it.
*Rule:* "nothing is cut off on any page" must mean all of every page.

**5. Words cut off at the foot of a card were not looked for.** Only left and right. The
card of a circuit is 58 points tall, which holds two lines. On a screen set to 125 per
cent the letters fall a little wider, "Transformer, bridge, capacitor, regulator: 220 V AC
becomes 12 V DC." takes three lines, and the third was cut off. 125 per cent is what most
laptops are set to.
*Mended:* a card is as tall as what it says. Words cut at the top or the foot are a fault
now, except where what scrolls says that it scrolls.
*Rule:* a check that looks one way finds faults one way. Ask of every check what it
would not see.

**6. A lesson was spoilt by the one before it.** "Transistors: NPN, PNP" lit the whole
panel in its last step, but only when "Capacitors: kinds" had been played before it. Two
causes that needed each other. The panel of a part remembered how far it was scrolled by
the number of the part, so the first part of the next circuit opened where the first part
of the last one was left. And there were two rules for "is this heading in sight", one in
the panel and one in the bench, two points apart: a heading that lay between them was
neither scrolled into sight nor counted as seen.
*Found by* playing all the lessons in a row in one application, as somebody watches them.
The test that plays each by itself, side by side, had passed all along.
*Mended:* one rule, in one place; and the place a panel was read to belongs to the circuit.
*Rule:* one thing decided in two places is two things. And things that follow each
other are tested following each other.

**7. What a lesson got wrong was written down, and passed.** The test of the lessons
gathered what was wrong with a step (the light not where it was meant, something to press
never found) as a note, "worth a look", and went on. Nobody looks at 1100 notes.
*Mended:* what is wrong with a step is a fault, and the test fails.
*Rule:* a check that only notes is not a check. If it is worth saying, it is worth failing.

**8. A sum that did not come out.** In the application of the board antenna:
"|Γ| = 0.35" and under it "SWR = (1 + 0.35) / (1 − 0.35) = 2.06". It is 2.08. The 2.06 had
been worked with 0.346 and written with 0.35.
*Found by* the new test that works every written sum again. *Mended:* the line shows
0.346.
*Rule:* show the figures you worked with. And a number that a person typed is checked
by a machine, every one: there were 196 sums then, and are 444 now.

**9. My own worked example was wrong, and the simulator said so.** For the lesson on a
resistor under the emitter I chose 330 kΩ, 2.2 kΩ and 470 Ω on 9 V, and the sheet said
3.92 mA. The circuit gives 3.30 mA: with those values the transistor is saturated, and
"the collector current is beta times the base current" no longer holds. The method on the
sheet had assumed something it never checked.
*Found by* the test that runs every worked lesson in the simulator. *Mended:* other
values, and the lesson now ends its working with the check that was missing: "is the
collector still above the emitter?"
*Rule:* the simulator is the answer key for the teacher too. And a method has an
assumption: teach the check with the method.

**10. Three sentences said that something was missing which had been added.** "There is
no regulator chip in the parts list yet", "There is no 555", "the example has one diode".
All three were written for 0.1.0 and stayed when 0.1.5 brought those parts.
*Mended:* each now opens the circuit that has the part.
*Rule:* a sentence about what is missing is a debt with no date. When something is
added, search for the words that said it was not there.

**11. Numbers that are spoken go stale.** "Here are ten things to design" is a recording.
With eighteen it was wrong, and so was "a hundred and fourteen lessons" in the README.
*Mended:* the spoken lines say no number; the README is counted again.
*Rule:* do not put a count where a machine cannot keep it.

**12. The checker had a fault of its own, and its count gave it away.** The first run of
the sums test worked 105 sums of 329 lines. That was too few: a side that ended in a
number was not read at all, because the reader asked for the letter after the end of the
line and took "there is none" for "this is no sum". Then a wrong sum, "323 K = 60 °C",
passed, because a rule meant for decibels was applied to every change of unit.
*Found by* the count the test prints, and by the test of the test: sums with a slip of
a finger in them, which have to be caught.
*Rule:* a checker says how much it checked, and a count that is too low is a finding.
And every checker is tried on things that are wrong on purpose.

**13. The name of what a lesson has lit covered what it named.** A lesson puts a small
gold tag on the rim of its light: "The views", "The parts", "The oscilloscope". Where the
light was at the top of the window the tag was put inside it instead, and there it lay on
the very thing it named. "Press 3D, at the top" was said to three buttons that could not be
seen under "The views". The bar at the top lost the name Kislap and its first two menus.
The list of parts lost "Select", Kisla's panel a line of what she says, the oscilloscope
its highest figure, the radio bench in 3D its heading. In every lesson, since the first
Kislap that was handed out.
*Found by* looking at the pictures of the new lesson about the radar, by eye. No test
could have found it: the tests that read the screen took the tag for furniture of the
lesson and looked under it, not at it.
*Mended:* the tag looks at what has been drawn in the frame and at what there is to press,
and takes the first place on the rim, above it, beside it or under it where it lies on
nothing. A test holds every step of every lesson to that.
*Rule:* what a helper draws over the application is part of the application. It is read
like the rest. And one fault found by eye is the sign of a missing test: write the test,
then see what else it finds.

![The name over what it names, before](pictures/learned/tag-over-views-before.png)
![And after](pictures/learned/tag-over-views-after.png)

**14. The tag said "The Smith chart" over the board in 3D**, and "The canvas: the circuit"
over the thermal view. The middle of each bench is one place that shows several things, and
it was named by the place.
*Mended:* it is named by what it shows now.
*Rule:* a name belongs to what is seen, not to where it is.

**15. "Leave practice" ran out of the panel.** After a wrong answer there are three
buttons in a row, and the panel has room for two and a half. Since practice problems
exist. The page "a problem that was answered wrongly" was among the pages that are looked
at (entry 1 added it), and it passed: the row is below the edge of the window, the panel
scrolls by a bar and not by the sign "More below", and only the sign was pressed to read
further.
*Found by* the test that presses everything, which opens its places in a window so tall
that nothing is out of sight.
*Mended:* the row goes on in a second one. And a page is now read to the foot of
everything in it that scrolls: what has no sign to press is turned with the wheel of the
mouse until it stands still.
*Rule:* "read to its foot" was true of what scrolls in one way, and was taken to be true of
all of it. When a hole is closed, ask what else has the same hole. This is entry 4 again,
one level down, and it was found only because two tests looked at the same thing in two
different ways.

**16. A sentence about a diode stood under every solved problem.** "The circuit differs a
little from the hand method: a real diode does not drop exactly 0.7 V", under Ohm's law
with one resistor as well. It was written when all the problems had a diode in them.
*Found by* reading the code beside the fault of entry 15. *Mended:* the sentence is chosen
by the parts the circuit has.
*Rule:* entry 10 again. What is said about a part belongs to the circuits that have it.

**17. The oscilloscope called a sine a triangle.** Twice over. A generator that feeds a
rectifier has its upper halves pressed down while the capacitor fills; that is as far from
a pure sine as a triangle is, and the scope judged by that distance alone. And a sine with
few samples to a period came out a tenth impure by the way the sum was done (the samples
between the first crossing and the last are not quite whole periods), which made it a
triangle too.
*Found by* a picture of the new lesson that designs a supply, taken in the moment after
the switch was closed.
*Mended:* the fundamental is taken by the sine that fits best, and a triangle has to have
straight ramps as well.
*Rule:* a measure that tells two things apart has to be tried on a third. And the
pictures of a new lesson are looked at, every one: this fault and entry 13 were both in
plain sight there.

**18. The first run of the test that presses everything found 219 faults, and 4 were
real.** It measured where each thing was once and came back to it minutes later, when a
card had arrived and everything had moved. It read the screen 0.35 seconds after a press
that begins a lesson, in the middle of a line being written. Neither is a fault of Kislap.
*Mended:* a thing is looked for where it is now, and asked about again if it moved while
the pointer was on its way; a press that begins a lesson is counted, and the lesson is
left to the tests that play lessons.
*Rule:* a new check is itself checked: run alone on the place it complains of, a fault
has to show again. One that does not is the check's own. A check that cries wolf is
switched off by the next person, and then it finds nothing.

**19. An instruction told the owner to delete the club's own script.** `tools/club/README.md`
said: open the script of the sheet, "delete what is in that file, and paste all of
`Code.gs` in its place". It took the file to hold the empty function Google puts there.
The club's sheet already had a script, with a function `syncForm`, and the instruction was
followed as written.
*Found by* the owner, who asked whether to run `syncForm`: a name that is not in Kislap's
script, standing beside the Run button.
*Mended:* Kislap's script goes in a project of its own and opens the sheet by its ID, so
the club's script is never opened; the page begins by asking what is already there, and
says how to take the paste back. A list that cannot be read is now said to be one, in
place of telling every member that they are not on it.
*Rule:* an instruction says what the reader should see before it says what to do, and
what to do when they see something else. And nothing that deletes is asked for without
the words "if it is empty".

### 0.1.7, 8 December 2026

**20. The owner was told to try the very file the tools build into.** "Open
`target-next\release\kislap.exe`", said the answer about signing in. He did, and left it
open. The next build could not put the new Kislap in its place ("Access is denied"), and
the tests that open a window would have run the old one.
*Found by* the build failing. *Mended for the moment:* a file that is being run can be
renamed, so the one he had open was given another name and went on running. *Mended for
good:* what he is given to try is a copy in a folder of its own (`dist\try`), which no
build writes to.
*Rule:* what is handed to somebody is a copy. The place a tool writes to belongs to the
tool.

**21. Words that move were ruled out before they were drawn.** The home page was asked to
be alive: animations, idle animations, Kisla. The fault of 0.1.0 was text that jittered,
and a page full of things that move is where that comes back. So the rule was written
first (`docs/DESIGN.md`, rule 9: what is written never moves, only what is drawn does;
everything that moves is something Kislap really does), and the page was built to it:
the parts of the page come in by clearing, not by sliding, so that every line is where it
will stay from its first frame.
*Rule:* when a request pulls against an old lesson, write down how both are kept before
the first line of code.

**22. Two tests failed because the computer was busy, not because Kislap was wrong.** The
whole check was run while the owner used the computer for something else. A test that
times the chip ("it must run faster than a real one") found 1.2 times in place of more
than 1.3, once. And one lesson of 151 was read in the fifth of a second in which the page
it had just opened was still coming in, with what lay under it showing through.
*Found by* the check failing, and by each test passing three times when it was run alone.
*Mended:* the chip is timed up to three times and its best run counts; a step of a lesson
is read when nothing is wrong with the frame any more, or after seven tenths of a second,
whichever comes first, and what is wrong then is held against it.
*Rule:* a test that goes by the clock on the wall says what it does on a busy computer.
"Run it again" is not an answer: the next person will not know that it is one of those.

**23. "Conducting 68 % of the time", then 27, then 66: a figure made of looks.** The panel
said how much of the time a TRIAC is on, how much of the time the output of a 555 is high,
how much of its light a lamp has. Each was made of what the part happened to be doing in
the frames in which it was looked at, sixty a second, smoothed a little. A part on the
mains switches a hundred and twenty times a second: each look finds it on or off as it
happens, and the figure was another one four times a second, with "Off: it waits for its
gate" in between. The DIAC beside it said "Blocking" and "Breaking over" by turns, the
lamp had 40 % of its light, then 44, then 39, and its halo shimmered. It had been so
since those parts were made, through every check.
*Found by* running the whole check a second time, on a computer that was busy: the figure
passed a hundred three times in five seconds, and the test that minds the width of a line
caught it. Entry 22 had just been written about tests that fail because the computer is
busy. This was the other kind: looked at alone the test passed, and the figure was wrong
all the same. That test minds widths, not sense.
*Mended, in four places.* What is said of a part that switches is measured in the time of
the circuit, from one switching to the next (`Rounds` in `unitlive.rs`), told in whole per
cent, and changed only when it has moved by most of one; the light, the power and the
resistance of a lamp are told as they are over a few waves. Under that lay a second fault,
of the simulation itself: a DIAC was fired at the end of whichever step of the solver
first found it past its voltage, up to a fifth of a millisecond late and another amount in
every half wave, so the lamp of the dimmer really did get another share of each. A
thyristor now says when it expects to reach its mark, as the 555 always did, and the
solver stops there. A share in whole per cent keeps the room of the figures it lately
had, so that one near a hundred does not push the words after it to the next line and
back. And there is a test that holds what is said against what was said a look ago.
*Rule:* a figure that says "of the time" is measured over time, by the clock of what it
measures. A look is a sample, and samples of something faster than the looks are noise.
And a test by the clock that fails once is read before it is run again: "it passes when
it is run alone" has two meanings, and one of them is that the fault needs company to
show.

**24. The first test of that mend passed because of how it looked.** It looked at the
dimmer six hundred times in a tenth of a second. That is a look every 167 millionths of
a second, which is a fiftieth of a half wave of 60 Hz to the last digit: the solver took
one step to a look, every half wave was stepped exactly like the one before, and the fault
of the DIAC could not show. In the application, where a frame is seventeen thousandths of
a second and no two are alike, it showed at once.
*Found by* the test of the application's own panel, written beside it, which failed.
*Mended:* the looks of the test are as uneven as frames, and none is a whole number of
half waves.
*Rule:* what is uneven in use is tried unevenly. A test whose numbers divide each other
is suspect.

### 0.1.8, 8 and 9 December 2026

**25. The names of a part that stands upright were written across its wire.** The first
picture of the new motor showed "M1" and "TT 1:48" above it, with the wire to its plus
running through both. Where the names of a part with two pins go was decided by the
shape of its body: wider than tall, above and below; taller than wide, beside it. A motor
is round, and a lamp is: as wide as tall, and so "wide" whichever way they stood. A lamp
turned upright had had the same fault since 0.1.5, and no circuit that comes with Kislap
has one.
*Found by* looking at the picture, which is the rule of entry 17 once more.
*Mended:* a part with two pins lies the way its pins lie.
*Rule:* ask the thing itself, not something that usually goes with it. And the tests
look at the circuits there are: a part is tried turned, too, before it is called done.

**26. A battery said "6 V" and "6.00 V" by turns.** A reading keeps three digits and a
value is written short ("6 V"), and which of the two a number is, is said by whoever
writes it (`format_reading`, `format_si`). The line in the panel of a battery, "... at
its terminals while delivering ...", wrote two readings as values. Nobody saw it, because
in every circuit there was the battery always delivered something. The motor is fed in
pulses: between two pulses the battery delivers nothing and stands at exactly its 6 V,
sixty looks a second.
*Found by* the test of the look, on the first run with the new circuit in it.
*Mended:* the two readings are written as readings.
*Rule:* a new circuit is a new test of every old part in it. That is a reason to add
circuits, and a reason to run everything when one is added.

**27. The last frequency under the new plot was cut off.** "100 kHz" stood under the
middle of its line, and its line is the right edge of the plot.
*Found by* the test of the look, before anybody had seen the window: the window was put
on the list of pages in the same hour it was drawn.
*Mended:* the first name begins where the plot begins, and the last ends where it ends.
*Rule:* the longest case goes on the list with the feature (as "What went well" says of
the name of a member). It was right again.

**28. A measurement was taken a step later than it was asked for.** The frequency
response weighs what a probe shows against a sine "as it is now". The circuit was told to
run to a moment and stopped at the end of whichever step passed it: for a circuit with
nothing beside the solver, no step is cut short at a moment that is asked for. At 10 Hz
that was most of a degree, the wrong way.
*Found by* the test against the formula of the filter: a capacitor that was a quarter of
a degree ahead of what feeds it.
*Mended:* the step is cut to end at the moment, and the sine is taken as it is at the
time the circuit says it has got to.
*Rule:* an instrument reads the clock of what it measures at the moment it reads.
Entry 23 is the same rule from the other side.

**29. The corner of a filter was half a per cent low.** Where a curve passes "3 dB down"
was found on a straight line between the two points on either side of it, a tenth of a
decade apart. At a corner the curve bends.
*Found by* the same test, which knew the answer to four digits.
*Mended:* a curve through three points.
*Rule:* a test that knows the answer exactly is worth more than one that knows it "to a
few per cent": it found two faults that a loose one would have let through.

**30. The words of the new circuit had five holes in them.** "which takes          far
more than a pin of a board gives": the words were written over six lines of the source,
and five of the lines had lost the mark that joins a line to the next, so the indentation
of the source stood in the middle of the sentence. Every test was green: nothing was cut
off, nothing lay over anything, every letter had a font.
*Found by* looking at the first picture of the circuit in 3D, where its words stand
beside it.
*Mended:* the words; and two tests. What is drawn is read for a run of spaces in the
middle of a sentence, on every page, lesson and circuit. And the source itself is read,
every string of every file as the compiler reads it, for what is only said in a state
that no test brings about.
*Rule:* a kind of fault that was seen once is given to a test at once, before the next
thing is done. And where a test can read the source as well as the screen, it reads both:
the screen shows what is drawn today, the source what can ever be drawn.

**31. A figure taken at the end of a frame says nothing of a circuit that switches
fast, and it is not even a fair sample.** The panel of the running motor said "Voltage
33.4 mV". Across a motor on pulses there are 6 V while the transistor is on, a third of a
volt the wrong way while the current of the winding goes round through the diode, and
what the motor generates in the rest: the figure was one of these in one frame and another
in the next, sixty times a second, and had been so for every part of every circuit that
switches fast since 0.1.0. It was worse than chance. The solver has most to do just after
something switches, so most of the time on the wall is spent there, and that is where the
end of a frame finds the circuit: a voltmeter put across that motor showed a third of a
volt the wrong way, steadily, while the motor ran on 4.7 V.
*Found by* looking at the picture of the panel, and asking how a motor could run on 33 mV.
*Mended:* the solver keeps, for every node and for two gauges on every part, what was
read summed over time and its square summed over time (`kislap_sim::Gauge`). From those
the application knows how far a part was spread within each frame, and holds that
against how far the ends of the frames lie apart (`reading.rs`). A part that does as much
within the frames as between them is read as a meter reads it: its mean, or its RMS where
it swings about nothing, written anew five times a second, and the panel says which
("Voltage, mean"). A part that can be followed is shown as it is. The voltmeter and the
ammeter of the circuit show the mean. The cards under the figures work with the same
figures, and a transistor that is somewhere else in every frame is no longer said to be
"Off" and "Fully on" by turns.
*Rule:* a look is a sample (entry 23), and a sample taken when the work is done is taken
where the work is hardest. What is told of something faster than the looks is summed
where it happens, by the clock of what it measures.

**32. The winding of the motor rang with the few picofarads of the transistor.** Each
time the current of the winding was used up, winding and transistor swung against each
other three hundred thousand times a second for a hundred rounds. The scope showed a
wave after every pulse that no motor makes, the solver took nine hundred steps for every
pulse, and the circuit ran at a fifth of the speed it said.
*Found by* the picture of the scope, and then by running the circuit twice, the second
time with steps a twentieth as long: the same wave to the hundredth of a volt. So it was
the circuit as it was put to the solver, and not the solver.
*Mended:* the iron of the armature. What changes very fast does not go through a winding
as through a coil: the iron takes it up as a resistance does. With that beside the
winding the swing is over within a round, and the solver takes a quarter of the steps.
*Rule:* a part with nothing in it to lose energy will ring with whatever it is joined
to. Every real part loses some: when a model rings and the bench does not, look for the
loss that was left out. And before blaming the solver, run it finer: what stays the same
is the model.

**33. Readings were still written as values in five more places.** The leakage of a
diode was "4 µA" in one look and "4.00 µA" in the next; the sentences of the regulators,
the 555 and the other parts of several devices wrote what they measured as if it were
printed on them; so did the box that comes up when the pointer rests on a part, and the
meters on the drawing. Entry 26 had mended the one line the test complained of.
*Found by* reading the lines of the test that are "worth a look" and fail nothing: the
diode's stood among them.
*Mended:* every place where a figure of the running circuit is written was read through,
and each figure is now said to be a reading or a value by whoever writes it.
*Rule:* when one of a kind is found, look for the kind. And what a test only notes is
read by somebody, or it is noted for nobody.

**34. Two readings a whole period apart differed by "-7.45 nV".** Between the two
cursors of the oscilloscope, on a wave that was where it had been a period before. A
trace is kept in numbers of seven digits, and the difference of two of them is whatever
their last digits happen to be.
*Found by* looking at the first picture of the cursors.
*Mended:* a difference smaller than the trace is kept to is nothing.
*Rule:* a difference of two figures is no better than the figures. It is written with
the digits they have, not with the digits the subtraction gives.

**35. A wire ran through the name of a part, in four circuits.** In the new circuit the
value of the generator, "square 500 Hz 5 Vpp", stood across the wire that comes down
from the battery. Where names touch on a crowded drawing had been left, in the test of
the look, as something "for whoever draws the circuit to see to", and noted. The
circuits that come with Kislap are drawn by Kislap. A test for exactly that found three
more, which had been there since 0.1.1: the infrared sensor in two circuits, with a wire
leaving each of its four legs and its name beside it either way, and the transformer of
the supply from the wall.
*Found by* looking at the picture of the new circuit; the other three by the test that
was then written.
*Mended:* the battery of the new circuit stands further off. The names of a part with
legs on both sides may now go under it or over it, between its legs, where neither side
is clear; that mended the other three, and does the same in a circuit somebody draws.
*Rule:* "somebody should see to it" names nobody. Where the somebody is this project,
the note is a test. (Entry 33 is the same rule: what is only noted is read by nobody.)

**36. A lesson that was played in a hurry pressed the cross of its own bar.** The bar
with the words of a lesson goes out of the way of what a step lights and presses, from
the foot of the window to its head, and takes a quarter of a second over it. A lesson at
its own pace has a hand that takes most of a second to get anywhere. A run that checks
the lessons plays them in a hurry, and its hand is there in a tenth: now and then it
pressed while the bar was passing over the very button, and the press went to the bar,
to its cross, which puts the lesson away. "9 of its 13 steps were seen", once in three
runs of all the lessons in a row, and never when the lesson was played by itself.
*Found by* the whole check, the third time it was run that evening. It did not happen
again when it was tried, alone or with the lessons before it: what found it was reading
how a lesson can end before its end, of which there are four ways, and only one that a
lesson can take by itself.
*Mended:* a hand that is where it is going waits until the bar has gone from there and
stands still.
*Rule:* two things that move, each right by itself, are tried at the speed of the
faster one. And a test that fails once in three is not "flaky": something in it is
sometimes true (entry 23 said so of a test by the clock, and this is a second time).

### 0.1.9, 9 December 2026

**37. The moment two diodes let go at once had no answer.** The test of the L293D never
came back: eleven minutes of the processor before it was stopped by hand. A motor that
runs, and a bridge that is told to let go of it. The current of the winding goes round
through two diodes, up into the supply and up out of ground, and is used up in a tenth of
a millisecond. At that moment both diodes let go together, and the two ends of the motor
hang on nothing: what the motor generates says how far they are apart, and nothing says
where the pair of them is. The solver tried one answer and the other by turns, a tenth of
a picosecond at a time, for ever. The L298N, with other diodes, came through the same
moment by luck.
*Found by* a test that hung, and then by giving the run a limit by the clock and having
it say where it stood: 14.8 millionths of a second after the bridge let go.
*Mended:* each end of a motor has a hundred picofarads to ground inside a driver, which
is what the transistors there have. A capacitor cannot jump, so there is always an
answer. And `Bench::run`, which every test of a circuit goes through, gives up after two
minutes by the clock and says "the solver is stuck", with the moment and the step.
*Rule:* a point that nothing holds has to be given what every real point has: a little
capacitance. And a test that can wait for ever is a test that cannot fail: it is given a
limit, and its failure says where.

**38. The rush of every start made a motor "too hot".** The first picture of two motors
on an L298N showed "96 °C" in orange beside each of them, a second and a half after they
had started. A motor takes ten times its running current for the first hundredths of a
second, and every part came to its temperature within a second, so that a mistake shows
while one still looks: a burst of twelve watts was read as a motor at twelve watts.
*Found by* looking at the picture.
*Mended:* how long a part takes to warm is the part's own (`UnitDef::warms_in`): a chip
a second, a motor or a servo five. Held still, a motor is still hot within seconds.
*Rule:* how fast something answers is part of what it is. One figure for everything is
right for the thing it was chosen for.

**39. A battery that every beginner reaches for, and it sagged as it does.** The same
picture showed the 9 V block at 92 °C and at 8.4 V. That is what a 9 V block does with two
motors on it, and what the people who sell robot kits do not say. The circuit that comes
with Kislap now has the holder of two lithium cells that such kits come with, which is a
new kind of supply; the block is still there to be tried.
*Rule:* (a success, kept for that) the simulation told its author something true that he
had not put into it. A circuit that is to be an example is run before it is believed.

**40. A reading of nothing was "-20.7 pV".** In the box under the pointer, over a driver
that nothing was joined to: every one of its legs with a few picovolts, one way in this
look and the other in the next. Entry 34 had mended the same thing between the cursors of
the oscilloscope, and nowhere else.
*Found by* a picture that was taken for another reason.
*Mended:* in `format_reading` itself, through which every reading is written: less than a
nanovolt, or a picoampere, is written as a meter shows nothing. The first mending wrote
"0 V" and "0 A", and the test of the look failed at once: a current that comes and goes
was "9.50 mA" in one moment and "0 A" in the next, four letters shorter, and the lines
under it moved up and down with it. It is "0.00 V" and "0.00 mA" now, as wide as the
readings it stands among.
*Rule:* when one of a kind is found, look for the kind (entry 33, a third time). And
what mends one thing is run against everything: the width of a figure is something a
test knows about and its author forgot.

**41. A value too long for its column pushed a whole panel out of sight.** "high above
2.3 V, low below 1.5 V" as one value in the list of what a driver's datasheet says: the
list grew wider than the panel, and every line of the panel with it, by twenty-six points.
*Found by* the test of the look, the first time it was run: 28 faults, all in two circuits
and all with the driver selected.
*Mended:* a value in that list is a few words. The two levels are two lines.
*Rule:* (a success) this is what the tests of 0.1.6 are for. It was seen before a
picture was looked at.

**42. Where a pulse begins was taken from the wrong end of a step.** A servo that was
sent pulses of 1472 µs by a generator stood at 89.6°, not at 90°. The edges of the
generator take forty millionths of a second, a pin of a board changes at once, and the
servo read "when did my wire go up" off the end of whichever step it noticed in.
*Found by* the first test of the servo.
*Mended:* the wire is taken to pass its mark on a straight line between two looks, and
as far up the rising edge as down the falling one, so that sharp edges and slow ones give
the same width. A servo on a pin of 3.3 V is told as well as one on 5 V.
*Rule:* what happens between two looks is found on the line between them, not at either
end. (Entry 28 was the same thing: a measurement taken a step late.)

**43. A sentence about what a circuit does was written before the circuit was run.**
"128 of 255 is half the voltage, and roughly half the speed", in the panel of the L298N.
With its pulses on the pin that enables a bridge, the bridge lets the motor go between
them, and a motor with nothing on its shaft then keeps most of its speed: at six tenths of
the time it ran at 86 per cent. A driver that brakes between its pulses does give six
tenths. The makers call the two fast and slow decay, and no kit says which it has.
*Found by* the test that was written to hold the sentence true.
*Mended:* the panel says what each chip does between its pulses, and what that means.
*Rule:* every sum that is written is worked again by the machine (0.1.6). A sentence
that says what a circuit does is a sum too: it gets a test, or it is not written.

**44. The name under a part was written across its own leg.** A row of all the new
parts, each alone, to look at them: the name of the third stood under it, on the leg that
leaves it downwards. Names go under a part only when both its sides are taken, which no
circuit that comes with Kislap had with such a part.
*Found by* looking at that picture.
*Mended:* what is written under or over a part begins beside a leg that leaves it there.
*Rule:* a picture of every new part by itself, and one of all of them together, before
any of them is believed. The circuits that come with Kislap are the tidy cases.

**45. A test of steadiness was only as steady as the computer was idle.** "What switches
too fast to follow is read as a meter reads it" failed when more tests ran beside it than
before: the circuit got through forty pulses in the moments a mean is taken over, not two
hundred, and a mean over forty pulses and a part of one moves by seven per cent.
*Mended:* the test counts the pulses the circuit got through, and holds the figure to
what so many pulses allow: three over their number, and no less than a twentieth.
*Rule:* a test that goes by the clock on the wall says what it needs of the clock, and
measures whether it got it (entries 23 and 36 said so of two others).

**46. A lesson said what a part keeps, and the circuit beside it showed another figure.**
The lesson about the H-bridge was written from the notes: "less the 1.6 V that the red
board of every robot kit keeps: the motor gets 5.8 V". The circuit that comes with Kislap,
opened to look at something else, showed 1.5 V and 5.9 V. And the catalogue said of the
same board "2 V and more", which is its datasheet at an ampere, not at the sixth of an
ampere a small motor takes. Three places, three figures, and the test of the sums passed
all of them: each sum added up.
*Found by* running the circuit before the voice was made.
*Mended:* one figure in the three places, the one the circuit shows; the table of the
lesson gives what the datasheets give, each at the current it is given for. A test reads
the sheet of the lesson and measures a driver with that battery and that motor
(`the_lessons_say_of_a_driver_and_a_servo_what_they_do`).
*Rule:* entry 43 again, for lessons: a figure that says what a part of Kislap does is
measured in Kislap first, and a test holds it there. That a sum adds up does not make its
numbers true.

**47. The light of a last step was on the bar, and the words were about a motor.** Both
new lessons ended with a sentence that belonged to a drawing, said over the circuit with
the light on the bar at the top, where "Practice has this circuit" points in other
lessons. No test minded: the light was where it was told to be.
*Found by* looking at the picture of every step of the two lessons.
*Mended:* the sentence has its drawing, and the last step is about the circuit that is
open, and lights what it speaks of.
*Rule:* the pictures of a new lesson are looked at, every step of it, before its voice is
made. What words are about is not something a test knows.

**48. A board of twenty pins made a circuit of twenty unknowns into one of sixty.** The
circuit of two motors and a board ran at a twentieth of the speed of a watch while its
pulses ran: a picture of it taken seven tenths of a second later than another showed its
clock five hundredths of a second further on. The guess was the hundred picofarads of
entry 37. So it was written down where every step of two thousandths of a second
went, and then where the time of a step went: most of every sum the solver did was about
pins of the board that nothing was joined to. Each pin of a board is a source in the
solver, with a node and a current of its own. The board has twenty, the circuit uses
six, and what a sum costs grows with the square of what there is to find.
*Found by* a clock in a picture, and then by measuring, not by the guess.
*Mended:* a source with one end on a node that nothing else is joined to is not solved
for with the rest (`sim.rs`, `Hanging`): its free end is where it holds it, and it passes
nothing. What a sketch does to an open pin no longer sends the solver back to short
steps either. Every circuit with a board gained by it: the same answers to the last
figure, and the sums of the solver in half the time.
*Rule:* measure before mending: the guess was wrong, and mending it would have cost a
day. And where the cost of a thing grows with the square of a count, look at what is
counted that need not be.

**49. The step after a jump was judged by the slope across the jump.** The same list of
steps showed the solver at steps of a nanosecond after every edge of a pulse, and thirty
steps on its way back, twice in every round. The first step after a sudden change is
taken blind, as it has to be. The next one set out from the slope that the first had
left, which is the mean slope across the jump, and its error was reckoned from that: four
hundred times too large, for a capacitor that had settled within the first step.
*Mended:* that second step is not judged either. Every step after it is, as before.
*Rule:* an estimate is as good as what it sets out from. Where that is known to say
nothing, the estimate is not asked.

**50. What is still slow, said where it is seen.** After the two entries above that
circuit runs at an eighth of the speed of a watch while its pulses run, and at the speed
of a watch otherwise. Two bridges switched five hundred times a second are sixteen diodes
that change their minds four times in every round, and each time the solver has to find
out again who conducts. Counting what every circuit asks of the solver, to hold it there
by a test, showed two more that do not keep up on the computer Kislap is made on: the
tone from two transistors, at a fifth, as it has been since 0.1.0 (its sound is right
all the same: it is made from what is measured, not played as it comes), and the motor
on pulses of 0.1.8, at eight tenths. The other forty-four keep up.
*Not mended:* that wants a solver that keeps the pattern of its matrix from one sum to
the next, and a board whose chip is run by its events and not sixteen cycles at a time
(it takes half of a second for every second by itself). It is in `docs/NEXT.md`. The
words of the circuit say that its clock goes slower than a watch.
*Rule:* (kept from 0.1.8) what cannot be mended in the pass is said where the user
meets it, not only in a file he does not read.

### 0.1.10, 9 December 2026

**51. The solver worked through the nothing in its matrix, and passing over the nothing did
not mend it.** A solving of 32 unknowns took 14 millionths of a second, and 6.4 of them
went into factoring a matrix of which nine tenths is nothing. The first mend left the
plain way of factoring as it was and passed over the rows and the entries that were
nothing: the answers were the same to the last figure, and the factoring took 5.6. The
nothing does not stay nothing: taking the largest entry of a column for the pivot, whatever
row it stands in, fills the rows below with entries that were not there.
*Found by* timing the factoring alone, before and after, and not by the count of sums the
change was meant to save.
*Mended:* the solver is told once where a matrix can have something, which is the wiring
of the circuit, and looks for an order of the pivots that keeps the nothing where it is:
of the entries large enough for their column, the one with the fewest others in its row
and its column (Markowitz, as every circuit simulator since SPICE). The order is kept
and used for every matrix after it, and looked for again only when a pivot is no longer
large enough, which a rectifier needs once in two thousand solvings. The factoring takes
0.9 millionths of a second. `SimOptions::checked` has every matrix of every test looked
through for an entry that a part wrote where it was not said to.
*Rule:* time the step in between. A change that should help and is measured to help by a
tenth has not found what was wrong.

**52. Newton's method set out from where the unknowns stood, not from where they were
going.** Along the smooth stretch of a waveform every stage of every step took two tries:
one to find the answer and one to see that it was found.
*Mended:* a solving sets out from the curve through the last three moments the unknowns
are known at (`Simulator::foresee`). A rectifier takes 2.3 solvings a step where it took
4.3; what the circuits show is the same to two parts in a hundred thousand.

**53. A junction came down a thermal voltage at each try.** The step after a bridge
switches took 16 to 18 tries, and so did the step in which two transistors change places.
Written down try by try, the unknown that moved most moved by 0.02585 V each time: the
tangent of an exponential says by how much a voltage should fall, and an exponential
falls by a factor of e for each of those. A third of a volt is twelve tries.
*Found by* writing down, for every try, which unknown moved most and by how much. The
figure that came back twelve times running was the thermal voltage.
*Mended:* what the tangent says truly is the current. A junction that conducts and is
asked for less is looked at next where it passes that current (`settle_junction`,
`DiodeModel::settle`): a diode forwards and through its breakdown, the light of an
optocoupler, both junctions of a transistor. 10, 8 and 12 tries are 4, 4 and 5.
*Rule:* when a count is odd, write down what it is a count of, one by one.

**54. A solving that stood still was given sixty tries, and the step was made longer
again at once.** Two transistors that change places run away with themselves in less than
a nanosecond, and no step longer than that can be solved while they do. Half of the 2.3
million solvings a second of the tone were tries of solvings that never settled, and
each time two short steps had been taken the step was doubled and failed again.
*Mended:* a solving that comes no nearer in six tries is given up where the step can
still be cut; after a solving that did not settle, the calm steps asked for before the
step may grow are doubled, up to sixteen, and halved again each time a longer step is
taken; and where the error of a step is so small that one twice as long would be calm
too, one calm step is enough. A change of the two transistors takes 306 solvings where
it took 1035.

**55. Steps were held to what nobody looks at.** After the current of a winding is used
up its diode lets go, and the end of the winding swings to wherever a hundred picofarads
leave it. Three things had the solver follow that at steps of a tenth of a microsecond.
The hundred picofarads were judged like a capacitor of the circuit, and they are there
for the solver (entry 37). Every small capacitance was held to a tenth of a millivolt,
the junctions of a transistor among them. And the current of the winding was judged
against what was left of it: a thousandth of nothing, so a millionth of an ampere.
*Mended:* a part says which of its capacitances are there for the solver, and those are
solved for and not judged (`Device::stray`); a capacitance is allowed ten picocoulombs
(`lte_abs_q`), which is a tenth of a volt on a hundred picofarads and nothing on a
hundred nanofarads; a coil is judged against the largest current it has carried. A test
has a winding let go with each of the three left out: 59 steps are 93, 813 and 1186.
*Rule:* a tolerance that is a share of what is there says nothing when nothing is there.

**56. A measure that was not looked at before it was trusted, twice.** The changes above
were tried one by one, and each was to be thrown out if what the circuits show moved. The
first measure took the nodes the probes of a circuit stand on: the probes of the two
motors stand in the middle of a wire, where the measure found no node, and so it said
"nothing moved" of the circuit all of this was for. The second took every node, and set a
change against the node's own mean: the mean of a node on the mains is nought, and a
change of five thousandths of what it swings by read as 110 %.
*Found by* a figure too good to be true, and then by one too bad.
*Mended:* every node, its mean and its effective value, each change set against the
effective value. By that, what the 47 circuits show moved by less than a thousandth.
*Rule:* before a measure is trusted, look at what it is a measure of in one case by hand.

**57. What was tried and not kept, with what it did.** Fewer tries for a solving (10 or
15) doubled the cost of the two motors while junctions still came down a thermal voltage
at a time, and gained nothing once they did not. Shortening Newton's steps from the
eighth try left steps unsolved. A step cut to an eighth or a sixteenth where a solving
failed gained nothing. A first step after a change four times as long (a 32nd of the
largest) moved the sine an ESP32 makes from pulses by a third. A step grown by as many
levels as its error allowed moved the blinker by a fortieth. Trusting the estimate of
the error four times as far changed nothing, because steps come in powers of two.
*Rule:* (kept) what is thrown out is written down with its figure, so that it is not
tried again from the beginning.

**58. The chip was told of every microsecond.** The timers, the converter and the two
buses of an Arduino were asked in turn every sixteen clock cycles whether anything had
happened: 1.4 million times a second, for an interrupt that comes a thousand times.
*Mended:* the chip says how long nothing will happen in it (`Model::quiet`): to the next
time a timer raises an interrupt that is switched on or moves a pin it was given. It is
told then, and before the program looks at it, which is 0.57 million times a second
while a sketch waits in `delay`. Ten thousand timers drawn by lot never say later than
the thing happens. By the time the processor worked, the chip runs 3.1 times as fast as
a real one where it ran 2.8.
*Not mended:* most of what is left is the instructions themselves, each read and taken
apart again every time it is run (28 thousand-millionths of a second each on this
computer). A table made once when a program is loaded is the next thing to try; putting
the flags of a sum together in one go was tried, measured, and gained nothing.

**59. Speeds measured while the computer was at other work.** The owner had two Kislaps
running circuits while these were taken, and the same test gave 1.9 and 2.9 times the
speed of a chip a minute apart.
*Mended:* what is compared is counted where it can be (solvings, steps, how often the
chip is told), and timed by the time the processor worked for the program where it
cannot, three times over, the least of them taken. What is said of a speed says under
what it was taken.
*Rule:* (from 0.1.8, and wider) nothing is timed while the computer does something
else, and where that cannot be helped, the clock on the wall is not what is read.

**60. A file written back with other line ends is a file wholly changed.** `sim.rs` ends
its lines as Windows does, and was read, mended and written back with plain ones: git
showed 3231 lines changed for four hundred.
*Found by* `git diff --stat`, before anything was committed.
*Mended:* a file is written back with the line ends it has in git (`git ls-files
--eol`), and the count of changed lines is looked at after every large edit.

### 0.1.11, 9 December 2026

The owner asked for "a full bug scan", then to "optimize the app", then to "sort the
folders". Every test passed before it began. What follows was there all the same.

**61. Three quarters of a gigabyte for a drawing of a circuit.** Kislap held 792 MB of
memory with a small circuit on the screen, and over a gigabyte in the 3D view, on laptops
that have eight of them, or four. Every test counts what is drawn; none had ever looked at what is kept.
The library that speaks to the graphics card asks for memory 256 MB at a time, which is
right for a game, unless it is told otherwise.
*Found by* reading what the process holds, as the task manager of Windows shows it to
anybody: a look that takes a minute, and was never taken.
*Mended:* it is told that less will do (`MemoryHints::MemoryUsage`): 184 MB, and a frame
takes as long as before.
*Rule:* before a version goes out, look at the program as the computer sees it: what it
holds, how many threads it has, what it takes while nothing moves. A test of what it
shows says nothing of what it costs.

**62. What is loaded is running.** Kislap asked for every way to the graphics card and
took Direct3D 12, always. Vulkan and OpenGL were loaded all the same: three more drivers
in the process, five more threads, and one of them, Intel's, was seen to take a tenth of
a processor while Kislap was held and nothing moved.
*Found by* listing the threads of the process with what each takes, and the libraries it
has loaded: the busiest thread was not one of Kislap's.
*Mended:* Direct3D 12 is asked for alone where a real card has it, which is asked first.
A computer without it keeps all three, as before.
*Not what it seemed:* on an idle computer, some hours later, that thread took 0.6 %, not ten.
What it does depends on what else is open. The first figure was true when it was taken
and is not the gain: the gain that can be shown is 2.2 % to 1.4 %, and five threads.
*Rule:* know every library and every thread of the process by name. And a figure taken
once, on a busy computer, is where to look, not what to promise.

**63. A window that nobody sees was drawn sixty times a second.** Put away, Kislap went
on laying out every frame: a fifth of a processor, for as long as it stayed down.
*Mended:* ten frames a second while the window is put away, and the circuit runs on. Two
things would have gone wrong if that had been all: a buzzer is given to the speakers
frame by frame and would have changed its note ten times a second, and a script counts
its frames. Both keep their pace, and a test holds all three.
*Rule:* when something is made to happen less often, ask what else went by its clock.

**64. A fault had no way to be told.** Kislap has no console behind its window. A window
that could not be opened, and a fault in the program, both ended in nothing at all: the
one thing a person then knows is that it does not work. And a fault on the thread that
runs a circuit left the circuit standing with its steps a second still on the bar.
*Found by* asking, of every thread, what happens when it stops: nothing had stopped.
*Mended:* a note and a window of the system for the first two, a second start without
the graphics card, and a thread that is replaced and said to be (`mishap.rs`).
*And the mend was wrong the first time:* the thread that took the place of the broken
one counted the circuits it was given from nought, and the application waited for
results numbered seven, for ever. The test that breaks the thread on purpose found it
before anybody else did.
*Rule:* a mend for something that never happens is tried by making it happen. What
replaces a thing has to take over where the other stood, and only a run shows whether
it does.

**65. A `const` of 140 MB.** The table of the recordings of the voice was a `const`, and
a `const` is written out anew wherever it is named. The program of the tests held the
voice twice (313 MB). Every build wrote it again into what the compiler keeps to build
fast, once for each way Kislap is built: 80 GB in three days.
*Found by* sorting the folders, which he asked for: the folder Kislap is built in came to
136 GB by the count of its files, and 80 GB of the drive were free when it was emptied.
*Mended:* a `static`, which is one thing in one place; the program of the tests is
173 MB, and `tools\tidy.ps1` frees what building leaves behind.
*Rule:* data that is built in is a `static`. And look at the size of what a build leaves:
it is the cheapest sign there is that something is copied.

**66. A measure that could not tell.** The thread of a circuit seemed to take a third as
much when the window was put away, and waking it less often looked like a gain. Timed
four ways, the same work took 7, 10, 12 and 14 % of a processor, in no order: a laptop
changes the speed of its processor with the load, and what a light load takes says more
about the laptop than about the program.
*Mended:* nothing was changed on those numbers. What can be counted is counted; what has
to be timed is run flat out, several times and turn about, and the middle is taken
(`what_this_build_does_with_a_second`).
*Rule:* (to 59) a light load cannot be timed on a laptop at all.

**67. Building the whole program as one piece gained nothing.** It is the first thing
that is said to make a Rust program faster. Measured here, thin and fat, beside a build
in which each crate is one piece: the solver and the chips were as fast in all four to
within what two runs differ by, and the frames gained 7 % from the one piece per crate
and nothing more from the rest.
*Rule:* what everybody says is fast is measured like anything else, before it is paid for
at every build.

**68. Two faults that only an eye could find.** The plot of a frequency response lay
over the next circuit that was opened, and Esc did not put its window away; and on a
computer without speakers a line of the File menu read "plays through ...ng: Windows has
no speakers to give", cut at its front as a path is. No test of the look holds anything
against a window that stays, or against words that are whole and say nothing.
*Found by* taking a picture of every circuit and every page and looking at them all.
*Rule:* the pictures are taken and looked at before every version, as the check is run.
`kislap --audit` and a script of `shot` lines make them in five minutes.

**69. A chain of commands with one place to write to.** Four builds were chained with
`&&` and a `>` at the end: what the first three said went nowhere, and for half an hour
there was nothing to read.
*Rule:* each command of a chain writes for itself.

**70. A check that read the names of the files, and not the files.** The step of the
regular check that looks for a long dash handed the search a list of file names, as
words. The search looked at the names, found no dash in any of them, and said "0 file(s)
with a long dash" for as long as the step has been there.
*Found by* a second search, written for this pass in another language, that did not
agree: it found eleven, all in `docs/books`, where the chapters of the three books are
named as their books name them. Nothing else had one: the rule had been kept by hand.
*Mended:* each file is searched by its path; the step says how many files it read; and it
tries itself every time on a file that has a long dash, and is not well if it does not
see it there. The names of the books' chapters are left as the books have them.
*Rule:* (again: see 0.1.5 below, "the check ran nothing and said all was well") a check
has to have been seen to fail. One that has only ever said yes has not been tried.

### 0.1.12, 10 December 2026

The owner asked to "finish what we are still missing", and to "always do the full bug
check". Three things were finished: a copy of the circuit kept against a fault, a start
that died told to the next one, and a program of the chip read once into a table. What
follows went wrong on the way, or had been wrong for some time.

**71. "Most of what it costs" was a guess.** Under 0.1.10 it was written that the chip
"still reads and takes apart every instruction each time it runs it, and that is most of
what it costs now". The table of a program was planned on that sentence. Built, and held
to the old way instruction by instruction, it made the chip a third faster: taking an
instruction apart had been a quarter of what it costs (5.5 of 22 billionths of a second),
not most of it.
*Found by* the measure that was written with the table, which runs the same loop both
ways, turn about.
*Rule:* where the time goes is measured before the cure is planned, not when it is built.
"Most of" is written with a number behind it, or not at all.

**72. Two runs, and two answers.** The same measure was run twice. Six programs came out
1.25 to 1.77 times as fast in the first run, and 1.33 to 1.50 in the second: the two
motors 1.77, and then 1.34. Only the small loop was the same both times. By the second
run the first was already in the words for the Store: "a quarter to three quarters
faster".
*Mended:* the words say "about a third", and `docs/NEXT.md` has both runs side by side.
*Rule:* (to 59 and 66) a figure that goes into words for other people is taken twice,
and what the two do not agree on is not said. Half of a pair timed before the laptop
changes its speed and half after is not a ratio.

**73. "A test cannot stop the program it is."** So it was written into the ledger of the
tests, as the reason why a Kislap that is stopped by the task manager had been tried by
hand only. It stood for an hour. A test can start another Kislap and stop that one: all
it took was a way for a run that a script works to leave what a person's run leaves
(`--keep-in`), six lines. The two trials by hand are two tests now, and each passed the
first time, because the trial by hand had been done before.
*Rule:* before "this cannot be tested" is written down, ask what the program would have
to take as an option for a test to do it.

**74. The picture of the wrong run.** The test that brings a circuit back runs the same
script a second time, to see that nothing comes back twice. Both runs wrote into the same
folder. The picture that was looked at, for the words Kislap says, was the second run's:
the circuit without its change, and no words. For a minute it looked as if nothing had
come back, while the test said that it had.
*Mended:* the second run has a folder of its own.
*Rule:* every run of a script writes where no other run writes.

**75. What can be measured of a voice is not what is heard.** The voice is 140 MB of the
162. Kept as Ogg Vorbis it would be 49 to 73 MB, and by two measures (how far the signal
stands over what differs, how far the spectrum is off) every setting that was tried is
further from the recording than what there is now. Those measures count exactly what
such a way of keeping sound throws away on purpose, because nobody hears it.
*Mended:* nothing was decided on them, either way. Three sentences are laid out three
ways each, with what each answer would save, for the owner to listen to.
*Rule:* what only a person can judge is put before the person, made easy to answer. It
is not decided by the number that happens to be at hand, and not left undone for want of
one.

**76. A folder that "can be deleted at any time".** The README said so of `target`, and
under 0.1.11 the owner was told that its 32 GB are his to clear. `target/voice/wav` is
in it: the 1373 recordings the voice was made from, which the films are cut from and
which any other way of keeping the voice starts from. Spoken again they take hours.
*Found by* looking for those recordings, for 75.
*Mended:* the README and `tools/README.md` say to move that folder out first, and he was
told. `tools\tidy.ps1` never touched it: it frees only what the compiler keeps.
*Rule:* before a folder is called safe to delete, list what is in it. What a tool leaves
is not all of one kind.

**77. A line that was there already.** What a script writes out of the state of Kislap
(`dump`) was given `dirty` a second time, forty lines below where it has stood since the
first version. The second wrote the same value over the first, and nothing showed.
*Found by* reading the whole change of the pass from the top once more, a day after it
was written and before the check was run: a test five versions old reads that very line.
*Rule:* the change of a pass is read as a whole before it is checked. A line too many,
and a remark that is no longer true, are found there and nowhere else.

### 0.1.13, 10 December 2026

The owner said "dont stop until you finish the still not done section", and asked for the
things to design that end in a circuit that is built. This pass is the first part of that:
relays and MOSFETs on their boards, the ULN2003A, and a stepper.

**78. A supply drawn the wrong way round, and every test passed.** The circuit of the
stepper had the battery of the motor turned over: its plus on the ground of the board of
the motor. The circuit was wired completely, the solver took it, nothing in it went wrong
in a good while, and the motor stood still with 4 mA in each coil.
*Found by* looking: the first picture of it had the scope at minus 4.8 V, and what the
motor told of itself was eight noughts.
*Mended:* the battery; and a test now runs each of the three circuits of this pass for
what it is there for. The stepper makes half a turn in two and a half seconds and a whole
one in five; a press of the button lights the lamp behind the relay and the next puts it
out; the MOSFET is on for six tenths of the time.
*Rule:* a circuit that comes with Kislap has a test of what it is for. "It simulates" is
true of a circuit that does nothing.

**79. Two transistors for every switch.** The ULN2003A was first built as its sheet
draws it, two transistors and three resistors for each of its seven switches. The
circuit of the stepper then asked 6.3 million of the solver for a second, more than two
bridges and a board, and ran at seven tenths of the speed of a watch.
*Found by* the test that counts what each circuit asks, which named it the second
heaviest of fifty, and by the clock of the picture run: two seconds of the circuit in
three of the watch.
*Mended:* each switch is a switch, thrown beside the solver when its input is up, with a
junction and an ohm behind it that make it keep what its sheet says. 3.0 million, and it
keeps up. The relay boards kept their one transistor: there it is the transistor that
teaches.
*Rule:* (to 51) a part is built of devices where the devices are what is to be seen,
and of switches where it is its table. Count what a new circuit asks before anything else
is looked at.

**80. A model fitted to one figure.** The stepper was fitted, with a small model in
Python, to start at the pace people report. Nothing was asked of it but "does it start".
In Kislap it lost three steps of 204 when it was turned round at a hundred steps a
second, and twenty-three of 200 from rest at the same pace: with next to nothing to damp
it, its rotor swings 105 times a second about where its coils hold it, and a hundred
steps a second push it in time with that.
*Found by* two tests written for other things, which happened to step it at a hundred.
*Mended:* what its own coils do to it as it turns was put in (it is not a guess: the
square of its torque for each ampere, over the resistance of a coil), what rubs was
raised, and it was fitted again against twelve paces there and back, and against the
torque of its sheet.
*Rule:* a model is tried at every pace it will be used at, forwards and back, before it
is believed at one. What swings has a pace of its own: step it at that one first.

**81. The last look while it was on.** A MOSFET that is given pulses tells what it
passed while it was on. It told 0.86 mA where half an ampere flowed: the last look at it
while its gate was still above the threshold was when the gate was on its way down and
the channel all but shut.
*Found by* the test of exactly that figure.
*Mended:* it tells the most it passed since it came on, which is where the current had
got to.
*Rule:* what is told of a state is taken where the state is settled, not at its edge.

**82. Rows too long for their panel.** "With 3.3 V at its input" beside "6.3 Ω, 23.8 mA
at the most" made the table of the board wider than its panel on a screen at one and a
half times its size, and everything under it was cut at the right. And five tiles more
made the list of parts longer than the window the tests look at it in.
*Found by* the tests of the look, both: they were written for this.
*Mended:* shorter rows ("From 3.3 V", "6.3 Ω, up to 23.8 mA"), and a taller window.
*Rule:* (what went well, again) the look is tested at every size, and what is added is
looked at by the same tests as what was there.

**83. A build behind a call that waits half a minute.** A build of three minutes was
started through the helper that waits thirty seconds for a command. The whole Python
session was restarted at the limit and lost what it held; the build went on by itself.
*Rule:* (to 69) a build is always started in the background, with what it says in a
file, and waited for in pieces.

### 0.1.14, 10 December 2026

The second part of "the still not done section": what feeds a board, and a motor without
brushes with what controls it.

**84. A program that waited for ever for its last byte.** The sketch of the board that
starts again says a line and waits until the line has left its serial port
(`Serial.flush()`) before it asks the servo for anything. In Kislap it waited for ever.
The flag that says "the last byte has left" was set the moment a byte was written; the
Arduino core clears that flag as it writes, and then waits for it.
*Found by* the first run of the new circuit: its serial monitor said one line, and the
servo never moved.
*Mended:* the port keeps the moment its last byte will have left, a start, eight bits and
a stop at the speed it is set to, and the flag is set then (`kislap-avr/src/io.rs`). A
test runs a sketch that writes twenty bytes at 9600 bits a second, waits, and goes on.
*Rule:* a flag of a chip is set when the thing has happened in the time of the chip, not
when it was asked for. A program that waits on it tells the two apart.

**85. A board that was judged before its supply was there.** Every circuit begins with
its capacitors empty. The rail of a board therefore rose from nothing in the first
ten-thousandths of a second, and the detector that watches it counted a fall on a board
that was only being switched on.
*Found by* the count on the card of the supply: one fall, in a circuit where nothing
gives way.
*Mended:* a board on its cable begins with its capacitors full, as one that has been
plugged in for a while; a board without one begins when its supply is there, and its
chip 65 ms after that; and no supply is judged in the first thousandth of a second.
*Rule:* where a circuit begins is a state like any other, and has to be one the real
thing can be in.

**86. Words that changed six times a second.** The card of a supply said one thing while
the chip was stopped and another while it ran. In the circuit that is there to show a
supply giving way, it is stopped six times a second: the words changed that often, and
what stands under them went up and down with them.
*Found by* the test that nothing jumps in any circuit.
*Mended:* for two seconds after a fall the card says that the supply keeps giving way,
how often it has, and how far it fell the last time, and nothing else.
*Rule:* what comes and goes is told over a while, in words that stay.

**87. A servo that let go at three volts.** A servo starts from 3 V. Kislap's also
stopped below 3 V: on a supply it pulled down itself it let go, the supply came back, it
took hold again, and so on many times a second, with the rail held near 3 V. No servo
does that. What switches its motor goes on switching until there is too little left to
open its transistors with, about a volt.
*Found by* the same circuit: the rail never fell to where the chip of the board stops,
and the fault the circuit is there for did not happen.
*Mended:* it starts from 3 V, and once it runs it stops below 1 V.
*Rule:* a threshold that a part crosses by its own doing wants two values, as every real
one has.

**88. A dip between two looks.** A board looks at the circuit when its program is next
given time. A dip of its supply that was over before that look was not seen, though the
detector of a real chip feels its supply all the time.
*Found by* reading what the scope showed against what the card counted.
*Mended:* the supply of every board is looked at after every step of the solver, and a
dip is kept for the board's next look.
*Rule:* what a chip feels without its program is watched at every step, not at the pace
of the program.

**89. The kick of a motor read as too much supply.** A servo that is switched off sends
the current of its winding back into its supply, and lifts it above 5.5 V for some
thousandths of a second. The card said each time that the chip had more than it stands.
*Mended:* that is said when it has lasted two hundredths of a second, and the
capacitors a board has on its rail are in the circuit, which take most of the kick up.
*Rule:* a limit that is about heat or wear is held against a while, not against an
instant.

**90. Three constants that put a motor a third too fast.** A brushless motor is sold
with its kV, its resistance and its idle current, and every guide reckons with those
three as with a motor that has brushes. Reckoned so, the A2212 took 24 A and lifted 1.4 kg
with the propeller every shop measures it at 15 A and 0.9 kg with, and turned at 9900
turns a minute where the one loaded line of its own sheet has 7650.
*Found by* a small model in Python, held against that line before a line of Rust was
written (the rule of 80).
*Mended:* the resistance of the motor grows with its speed, by one figure that is fitted
to that line. With it the model is within 2.5 % of the sheet and within 3 % of the
shops, and its best is where the sheet says its best is (`docs/RESEARCH.md`, 12.3).
*Rule:* the one line of a sheet that was measured under load is worth more than the
constants beside it. Hold a model against it first.

**91. A text that lost its line ends on the way into its file.** The words of the new
circuit were put into the Rust source by a tool, in a string of that tool which was not
marked as raw. The tool took the backslash at the end of every line for its own and
joined the lines, with the indent of each next line left in the middle of a sentence:
"three          wires". It compiled, and every test passed.
*Found by* the first picture of the circuit.
*Mended:* the text, and the whole change was searched for a run of spaces inside a
string.
*Rule:* what a tool writes into a file is read on the screen before it is believed. A
test does not read prose.

**92. A disc that was never drawn, and a list that was never emptied.** A propeller that
turns too fast to follow is a disc one sees through. The view of the board draws what
changes with every picture in a mesh of its own, and drew only what is solid of it. The
disc went into the list of what is seen through, which was neither drawn nor emptied:
it grew by a disc with every picture, sixty a second.
*Found by* the picture, which had no disc. The list would have been found by nobody.
*Mended:* the list is emptied with the rest of the mesh, and drawn.
*Rule:* when a picture lacks what was just written, find where it went, and not only
why it is not seen.

**93. Power that was nowhere.** A test holds that what a battery gives a speed
controller is what the controller and the motor turn into heat and what the propeller
does to the air. At a third of the throttle four hundredths were missing: what the
bearings of the motor take is a current to the solver, and a current source has no heat
there.
*Mended:* it is counted as heat of the motor beside its devices, and the work of the
propeller, which is a device too, is counted as no heat of it.
*Rule:* a part that passes power on gets a test that none is made or lost. It finds
what no other test looks for.

**94. A row too long for its panel, again.** "1000 turns a minute for each volt" beside
"kV" made the table of the motor wider than its panel, and everything under it was cut
at the right (82).
*Found by* the tests of the look, at once.
*Mended:* "1000 rpm for each volt".
*Rule:* (to 82) a value in the table of a part is three or four words. The sentence
goes into what is shown when the line is pointed at.

### 0.1.15, 10 December 2026

The third part of "the still not done section": a wire by its name, the four-wire bus,
and two radios with an air between them.

**95. A knob that counted from its other end.** The first of the two boards reads a knob
that the circuit puts at 35 hundredths, and the test held what it reads to 358 of 1023.
It read the other 65 hundredths. The share of a potentiometer is counted from its first
pin, and the part was drawn with that pin on the 5 V.
*Found by* the test of the circuit, the first time it was run.
*Mended:* the part is turned over in the drawing, so that its first pin is the grounded
one, and the text of the circuit says what the board then reads.
*Rule:* a part with two ends is tried for which end is which before a figure of it is
written into a text or a test.

**96. A modem that began to listen again every time it was asked.** The library LoRa
writes a setting of the modem with what it holds already each time a sketch asks whether
a packet has come: a hundred times a second, in the sketch that comes with Kislap. The
modem took every such write for a new setting and listened for something else from that
moment. A packet is 41 ms in the air, so none that came had been listened for from its
beginning, and none was read.
*Found by* the line of the modem, which gives the reason for the last packet it let
pass: "while it was not listening".
*Mended:* writing a register with what it holds changes nothing, in both radios.
*Rule:* a chip is held to what a library does to it, not to what its sheet shows a
careful program doing. And a part that says why it did nothing finds its own faults.

**97. A line that changed with every packet.** A radio that sends is between two packets
nearly all the time. Its line said "Sending" for the half of a thousandth of a second a
packet takes, and "Standing by" for the rest: ten times a second the words changed, and
what stands under them moved with them (86 again).
*Found by* the test that nothing jumps in any circuit.
*Mended:* a radio is told by what it is for, the one that sends and the one that listens,
and not by what it does in this instant.
*Rule:* (to 86) before a state is put into words, ask how long it lasts. What lasts less
than a reader needs is counted, not named.

**98. A row and a formula too wide for their panel, a third time.** The choice of where a
radio stands, and a formula of the link written on one line, made the panel of a radio
wider than it is, and everything under them was cut at the right (82, 94).
*Found by* the tests of the look, at once.
*Mended:* shorter names for the places, and the formula on two lines.
*Rule:* (to 82) the tests find it in a minute every time. It is still cheaper to count
the letters of a name before it is given.

**99. An example outside the band its lesson is about.** The four sketches of the first
circuit sent on channel 100, which is 2500 MHz. The band that needs no licence ends at
2483.5 MHz.
*Found by* the first stage of the thing to design, "A band that needs no licence", whose
sum is the frequency of a channel: the sum came out above the band it had just named.
*Mended:* channel 76, 2476 MHz, in the sketches, the circuit, its test and its texts.
*Rule:* what comes with a program that teaches is copied on to real boards. An example
is held to the rule it stands beside, by working its own sum.

**100. Every edge of a wire nobody feels was a moment the circuit was worked out.** A
chip is stopped whenever its program changes a pin, so that the circuit is solved at that
moment. The select wire of a radio goes down and up for every question a library asks
it, some thousands of times a second, and nothing in the circuit feels that wire: the
radio is told of it by the chip itself. Two boards with a modem each took thirty
thousand steps of the solver a second, and ran slower than a watch.
*Found by* the count of steps at the foot of the window, which was too high for a circuit
in which nothing moves fast.
*Mended:* the netlist counts the pins on every net. A pin with nothing on it but the
select wire of a radio, or the wire beside it, no longer stops the chip (`quiet`, in both
chips). Two thousand steps a second. A probe on such a wire is a pin more on its net, and
then every edge is seen again.
*Rule:* before a chip is stopped for the circuit, ask what in the circuit can feel it.
And read the count at the foot of the window for every new circuit: it costs a glance.

**101. A radio that was carried began its circuit again.** The test of the two radios
moves one of them with the command of the bench, and the circuit goes on. The panel does
it another way, through the function that passes on a changed part, and that function
knew a motor's shaft and a sensor's tilt as things a hand does, and not where a radio
stands: every change of "Stands at" made the circuit anew, with both sketches from their
beginning, at every step of a drag.
*Found by* reading that function while a way for a script to move a radio was written.
No test had gone that way.
*Mended:* where a radio stands is a thing a hand does. A test in a real window
(`tests/e2e/radios.script`) carries one off and back, and holds that the time of the
circuit went on and that what the board had said is still there.
*Rule:* a test changes a thing the way the user's hand does, or the way the hand goes
has no test. When a new kind of part joins a list that is kept by hand, look for the
other lists it belongs on.

**102. A packet that was taken back went out all the same.** When a packet is given up,
the library NRFLite takes the flag down, which lets the chip begin the same packet once
more, and empties the queue 40 µs later. A real chip needs 130 µs to settle before its
first bit and finds its queue empty by then. Kislap's put the packet into the air the
moment it was allowed to: one more than the fifteen it is set to.
*Found by* a count that did not divide: 272 sent again for 17 given up is sixteen each,
in a test in a window that was written for something else.
*Mended:* what a radio is about to send stays with it until its first bit, and a queue
that is emptied before that takes it back (`take_sent`, and the command that empties the
queue). A test does what the library does.
*Rule:* divide the counts. A figure that should be a whole number of times another, and
is not, is a fault that no threshold of a test would have found: the test said "at
least fifteen times".

**103. A name that read as another, and letters the board could not print.** The 3.3 V of
the first board was named `3V3` and the number of the board, as every other wire of it
is: `3V31`. And when it was named `3V3_1` instead, the board in 3D printed `3V31` again:
its lettering had letters, figures, a plus and a minus, and drew nothing for the rest.
*Found by* the pictures, both times.
*Mended:* the name, and the lettering has the marks a name of a wire may have: the
underline, the stop, the colon, the stroke, the tilde, the hash and the equals sign.
*Rule:* read a made-up name aloud before it is drawn fifty times. And what prints text
that somebody types says what it does with a letter it does not have: here it left it
out without a word.

**104. A trace with nothing on it.** The circuit of the two modems got a probe, and its
picture showed a straight line. What the probe is for happens for 41 ms once in two
seconds, and the scope was set to a fifth of a second across. And what the board that
listens says of every packet was a line of fifty letters in a monitor that shows
thirty-six: "-12.00 dB ag".
*Found by* the picture.
*Mended:* the scope of that circuit shows two seconds, so that the last packet is always
on it, and the sketch writes two short lines for each packet.
*Rule:* a circuit that comes with Kislap is looked at as it opens, for as long as its
slowest thing takes. What it shows in that time is what it teaches.

**105. A count in a paragraph of history, written over twice.** A test reads the README
for how many things to design there are. The only place that said so was the paragraph
about version 0.1.6, and for two versions that paragraph was given the new count: it
said that 0.1.6 had 23 things to design, when it had 18.
*Found by* writing the count for the third time.
*Mended:* the paragraph of 0.1.6 says 18 again, and the count of now stands in the
paragraph of now.
*Rule:* a test that holds a count in a text does not say where in the text. Put the
count where it is true, before the test is made to pass.

**106. A click that was over before the sketch looked.** A click of the mouse is down in
one picture of the screen and up in the next, a sixtieth of a second apart. The button
of a board was down for exactly that long, and a sketch that looks at its pin a hundred
times a second saw it, as long as the thread of the circuit took its two messages one
after the other with some of the circuit's time between them. On a computer that is busy
it takes them together: the button went down and up in the same moment of the circuit,
and no press was counted.
*Found by* the regular check, in the one run during which somebody was working on the
computer: a test in a window that had passed every time before failed once.
*Mended:* a button of a board, and a push button on the canvas, stays down for a
twentieth of a second of the circuit's time at the least, which is about the quickest tap
of a finger. A test presses and lets go in the same moment, and the sketch counts it.
*Rule:* a test that fails once on a busy computer is not to be run again until it
passes. It has found the one case in which two things that are meant to follow each
other arrive together. And what stands in for a hand is given the limits of a hand.

### 0.1.16, 11 December 2026

The last part of "the still not done section", lessons that design a thing, and the
answer to a student who held Kislap against another simulator.

**107. A circuit that was right, fed wrong, and no word of it.** A student drew the same
inverting amplifier in Kislap and in another program, and got 28 mV here and 3.99 V
there. In the other program the symbol of the op-amp had been turned over; drawn here as
it looked there, the two supplies came to the wrong pins. Kislap worked out what such a
circuit does, rightly, and said nothing: no mark at the supply pins, no line in the
panel, and an amplifier that went on giving millivolts for ever, where a real one is
dead in a moment.
*Found by* the student, who took it for a fault of the simulator, and could not have
known better.
*Mended:* the supply pins carry a plus and a minus; the panel and the overview say that
the supply is the wrong way round, by how many volts, and what to swap; after half a
second the op-amp burns out, and the line at the foot gives the reason.
*Rule:* a figure that is right is not an answer when the circuit is not the one that was
meant. Whatever can be put in the wrong way round says so where it is put in, and does
what the real part does.

**108. Every op-amp was held at its swing by the same spring.** What keeps the output of
an op-amp from going past its swing was as stiff for all 29 types as it had been made
for the first. A type that turns its output fast pushes harder, and went past: 30 mV for
every volt a microsecond. An LM741 was 15 mV out, a TL072 a quarter of a volt, an LM318
more than a volt, and two types that swing from rail to rail stood beyond their own
supply.
*Found by* the check of the sums, on the day it was written: it was the first test that
drove every type all the way and read where it stopped. The tests there were had tried
one type.
*Mended:* the spring is as stiff as the current the type can give asks for.
*Rule:* what is tried for one of a family is tried for all of it, and a table of types
is swept in a loop, not sampled.

**109. A regulator that could not be solved, and a source that was always strong.** A
regulator takes nothing below a threshold, then what its load takes, then more as it
loses hold: a curve with flat stretches. Fed through 100 kΩ, the solver leapt from one
stretch to the other and back, a million steps without one that settled. In the
application that was the circuit of the brushless motor with its battery taken out at
full throttle: it froze, and the controller burnt.
*Found by* taking a battery out of a running circuit, which is the first thing a student
does and no test did. Every test fed its regulator from a source that could feed it.
*Mended:* the solver keeps the two tries between which the answer lies and closes in by
halves. A test holds it against plain halving for a source that moves, and another
takes the battery out at full throttle.
*Rule:* a part is tried on a source that cannot feed it, and on none at all, as well as
on one that can.

**110. A pack of lithium cells that burnt at what it is made to give.** Every source
lost its heat as a 9 V block does. A pack of three cells that gives a motor its 15 A
warmed by hundreds of degrees in the reckoning, and burnt in the lesson that designs one
arm of a drone.
*Found by* the lesson, the first time it ran the motor at full throttle for longer than
a test had.
*Mended:* how much a source may lose goes with what it has inside, and the block is the
measure at the small end.
*Rule:* a number that was right for the one part it was written for is looked at again
when a second kind of that part is added.

**111. A burnt part under a new name.** The lesson on a dimmer burns the wrong board on
purpose and puts the right one in its place. The right one was burnt too: the kind of
the part had changed and its state had not.
*Found by* the lesson, as it was written.
*Mended:* another kind of a part is another part, and whole. The same kind again mends
nothing: for that there is "Replace with a new one".
*Rule:* what a lesson does with the application is what a student will do with it, and
is done once by hand before the words are written.

**112. A sum of the book that is rougher than the bench.** Two sums of the new check
did not hold as closely as a measurement would, and neither was a fault: the ripple of a
rectifier by the short formula is 9 to 14 per cent above what a capacitor does, since
the formula has it emptying for the whole of the wave; and a 555 with a small first
resistor runs one per cent slower than 1.44 / ((RA + 2 RB) C), since its discharge leg
keeps a tenth of a volt. Each was looked into until its reason stood beside its
tolerance, and for the 555 the finer sum agreed to a hundredth of a per cent.
*Rule:* measure before the tolerance is written, and when the bench and the book
differ, find out which of the two is rough before either is changed. A tolerance has
its reason beside it, or it is a way of looking away.

**113. A heading that one panel has and another has not.** Two of the new lessons put
their light on "Its program", which is what the panel of an Arduino calls it. The panel
of a board with a radio says "Its sketch", and the light lay on the whole panel.
*Found by* the test that plays every lesson and holds a light to the part it names,
before anybody saw it.
*Mended:* the heading has a name of its own for a lesson to use.
*Rule:* the one that was there since 0.1.5 (when a part of the screen moves, search the
lessons for its name) has a second half: two panels that show the same thing under two
headings are two names for a lesson.

**114. A test that signed the whole run out.** The test that presses everything presses
"Sign out". Who is signed in is one thing the whole program knows, and since this
version it decides whether 18 lessons can be played. Run in one go with the test of the
lessons, it left them locked, and each was reported as put away before it began.
*Found by* running the three long tests in one command, where `tools/check.ps1` asks
for each by its name.
*Mended:* the test puts back who was signed in.
*Rule:* a test that changes what the whole program knows puts it back. And when a new
thing comes to depend on such a state, the tests that change the state are looked at
again.

**115. A name that was taken twice, again.** A helper that starts a long job was called
`start`, and so was a variable that held a moment in time: the helper was gone for the
rest of the session, and the job it was to start did not run.
*Rule:* it is the rule of 0.1.5, kept this time by a list of the names that may not be
used for anything else.

**116. A check that shares the computer.** The regular check takes most of an hour and
works the application with the mouse. A heavy job beside it, or a file of the source
changed while it compiles, gives a failure that is no fault of the program, and an hour
is gone.
*Rule:* while the regular check runs, nothing heavy is started and no file it reads is
changed. What can be done meanwhile is reading, and writing what it does not read.

### 0.1.17, 11 December 2026

"Resolve the still open part", and "improve your verification checking": laws that every
circuit keeps, circuits that nobody drew, a count of what the tests do not notice, the
last 27 lessons, and a part that hears.

**117. A step a millionth of a billionth of a second long.** The application stops the
solver at the moment a chip wants something done, and the solver has a moment of its own
that it had meant to stop at. The two clocks could mean the same moment and differ in
the last figure. The solver then took a step from the one to the other: 10⁻¹⁵ s. Across
such a step the current of every capacitor is a difference of two equal numbers divided
by nearly nothing, and the next step set out from that slope.
*Found by* the books, the first time they were read: a capacitor took in power that no
source had given. Every voltage on the screen was right.
*Mended:* two moments nearer than a millionth of a millionth of the time they are at are
one moment (`NO_STEP`), and no step is taken between them.
*Rule:* where two clocks meet, say how near is the same. And hold what a simulator says
to the laws, as well as to the answer: the answer can be right while what is said beside
it is not.

**118. Settled by the nodes, and not by the junction.** A solving was taken for the
answer when no node moved by more than a thousandth of its voltage. At twelve volts that
is twelve millivolts, and the current of a junction on that node grows by more than a
half for them. The equations were solved to what was asked, and the transistor said a
current they had not been solved with.
*Found by* the books: at the node where a transistor meets a resistor the two did not
agree, by a few parts in a hundred where the circuit moved fast.
*Mended:* every part that bends says how far the voltages its current hangs on moved
between two tries, and half a millivolt across a junction is the most
(`JUNCTION_VOLTS`).
*Rule:* a tolerance is set where the steepest thing is, not where the unknowns are.

**119. A corner inside an amplifier.** The same fault a second time, on the day
the first was mended, in the one part that had been left out because it has no junction.
What holds the output of an op-amp at the end of its swing begins at a corner, at a node
inside the part. A try that went round the corner was taken for the answer. Nothing on
the screen was wrong and no law of the books was broken, for the books looked at legs
and this node is at no leg. The solver took 2 085 600 steps where 4919 do.
*Found by* a lesson: the new one on the intercom makes its amplifier clip, and ran at
three hundredths of the speed of a watch while it did. Nobody had counted steps. And it
needed a battery: on a supply without resistance the fault does not show, and every test
with an amplifier had such a supply.
*Mended:* the op-amp says how far its node went past its swing between two tries; the
books sum what flows into the node inside it; and a test counts the steps of an
amplifier that clips, on batteries.
*Rule:* when a fault is mended, look for its brothers at once: every part of the same
family, and the ones that were left out for a reason. Count the work as well as the
answer. And try a part on the supply a student will give it.

**120. One count for two causes.** A chip that stands too much heat is given half a
second, and so is one that is fed the wrong way round. Both counted in one place, and
the code for the heat took the count off again in every frame in which the chip was
cool. A 555 or a comparator that was fed the wrong way round never burnt, and no test
had asked one to.
*Found by* writing that test, for the regulator, the timer and the comparator.
*Mended:* each cause has its own count.
*Rule:* what is counted for one reason is not shared with another. And a thing that
"cannot happen any more" is asked to happen in a test.

**121. A warning under the fold.** What was wrong with a part stood in the overview
below its description, and on a small window below the edge.
*Mended:* what is wrong is the first line.
*Rule:* what somebody has to act on comes before what they may want to read.

**122. Work summed from the two ends of a step.** The books first held energy: the work
done on a part through its legs against its heat and what it holds. The work was summed
from the power at the two ends of each step. A small capacitor that charges within one
step has no power at either end, and all its work in between: the sum was wrong where
the circuit was right.
*Mended:* the law is held as power, at every moment, which needs no sum. The energy is
still kept, and said to be what it is.
*Rule:* a check that sums over time inherits the step. Hold the law where it holds at a
moment.

**123. The voice was kept by a folder that is nobody's.** Whether a step had to be
spoken again was known by the plain recordings in `target/voice`, a folder of the build
that any clearing out removes: six hours of speaking would have begun again. And the
recogniser listened to those plain recordings, not to the packed ones that are in the
application, which is what people hear.
*Found by* asking, for each open line, where the proof of it is kept.
*Mended:* what each recording was made from, and what was heard in it, are kept beside
the recordings and are part of the project (`recipes.json`, `heard.json`). The
recogniser unpacks the bytes of the application.
*Rule:* a check looks at the thing that is handed out. And what a check needs to know
is kept where the project is kept.

**124. Nine words in ten.** The voice was held to its words by how alike the two texts
are, and four fifths was enough. A step of fourteen words with its one figure wrong is
thirteen fourteenths alike. It would have passed.
*Found by* asking what the check would say to "4.7" read as "47". And then by its own
result: with the figures held as well, three old steps came back in which a share had
been heard without its end, "thousandths" as "thousands" and "hundredths" as "hundreds".
*Mended:* the figures of a step have to be the figures that were heard, all and in
order. How a thing is written is brought to one way first (1,000 and 1000, µF and
microfarads, twenty-five and 25), so that what is left to differ is words: 471 of the
1555 old lines came nearer to their words by that, 20 went a little further, and none
fell below the line. The three steps say it another way now, and so do two of the new
ones.
*Rule:* a score that averages forgives the one thing that matters. Ask of a check what
it would let through, with an example.

**125. The line ends of one crate.** The files of the solver end their lines otherwise
than the rest. A tool that wrote one back with its own line ends showed the whole file
as changed, for one line.
*Mended:* what edits a file keeps the line ends it found.
*Rule:* a tool leaves alone what it was not asked to change.

**126. A tool that copied the tree into itself.** The audit by changes copies the whole
tree to a place for scratch work. Told to keep that place inside the tree, where nothing
of the owner's is touched, it copied the copy.
*Mended:* it works from an export of the crate, beside the build.
*Rule:* what copies a folder is given a place that is not in it.

**127. A leak, forty thousand times.** The first touch switch lit without a finger. An
open switch is not nothing: it lets nanoamperes by, and two transistors one behind the
other make them forty thousand times more.
*Found by* reading the light before writing the words.
*Mended:* R3 holds the first base down, as it does on a real board, where the leak is
damp and flux. The lesson says so.
*Rule:* a circuit with a great gain is tried with nothing at its input.

**128. Three holes in the crate that reads what comes from outside.** `cargo audit` had
never been run. Its first run named three holes in the crate that reads JSON, which
reads the files of circuits and the answer of the club's list.
*Mended:* the crate was updated, and the check has a step for it. What is left are five
crates that nobody looks after, each written down with why it does not reach Kislap for
Windows.
*Rule:* what a program is built from is part of it, and is checked with it.

**129. A quarter of the changes went unnoticed.** A tool changed the solver in 200
places, one at a time, and ran its tests: 44 changes passed. Most of them were in how
the solver gets to its answer (a slope, a guess, a limit) or in whether its own alarm
rings. A test from outside sees the answer, and the answer was the same, a little
later.
*Mended:* thirty tests, some of which stand inside the solver: every slope against the
difference of what it is the slope of; the books fed a cooked figure; a solver starved
of tries. Two small faults came out with them: "-0k5" was read as plus 500, because the
sign was taken from the number and minus nought has none; and a regulator that is shut
lost its leak in a difference of two numbers near 25 A.
*Rule:* a test that passes says nothing of what it does not look at. Change the code
and see whether a test minds. An alarm is rung once, on purpose.

**130. An amplifier that worked against itself, three times.** The intercom was drawn
three times before it was right. Fed back through 4.7 MΩ with a capacitor at its output,
it sang at 116 Hz by itself. With an LM358 it had no gain left to spare at a thousand
hertz and gave a third of what it should. And without a filter in what feeds the
microphone, every push at the speaker pulled the battery down, the microphone heard
that, and the voice came out seven times weaker.
*Found by* measuring each before a word was written.
*Mended:* an NE5532, fed back for the steady state as well as for the signal, and R5
with C2 before the microphone. The lesson takes C2 out and shows the third fault, for
it is the one every beginner meets.
*Rule:* a great gain and a common supply are one loop. The fault that a design had is
worth a step of its lesson.

**131. A gate held down too hard, and a clap that was swallowed.** Two more from the
clap switch. A kilohm from the gate of the thyristor to ground took what was meant to
fire it. And a change to the microphone built the whole circuit again, and the clap was
gone with the old one.
*Mended:* 47 kΩ at the gate. What is set on a part by hand while the circuit runs is
set in the running circuit.
*Rule:* the second is the rule: what a student turns by hand does not start the
experiment again.

**132. A test that asked before the circuit had answered.** One test read a figure of
the motor half a second after starting it. On a computer that runs many tests at a time
the circuit had sometimes not answered once, and the test failed for the clock's sake:
once in three runs of the whole.
*Mended:* it waits for the first answer.
*Rule:* a test that fails now and then teaches people to run it again. It is mended the
first time.

**133. A line that ran off its sheet.** A sheet of working writes a line as large as
there is room for, and no smaller than ten points. A line that is too wide even then is
cut off at the edge of the sheet, and what is cut off is its end: the answer of the sum.
Twenty-one lines in twelve lessons were, every one of them written for 0.1.16 or 0.1.17.
*Found by* looking at a picture of the intercom lesson that was made for the README. No
check read a sheet as far as its edge: its sums were worked again, its words were
spoken, and it was looked at as a page for anything that moves.
*Mended:* `every_line_of_every_sheet_fits_its_sheet` measures all 263 lines of the 77
sheets with the letters the application draws them in. The 21 say the same in fewer
words, and their sums are still held.
*Rule:* what is drawn into a room is measured against the room, by a test, with the
real letters. Whether a text is right and whether it is seen are two questions.

**134. Half of what the check rang for was the check.** The check of the voice came
back with fourteen lines. Seven of them were its own reading of figures: "a hundred and
twenty" was read as 100 and 20 where the recogniser wrote 120, "a twenty-fifth" as 20
and 5, "2003" said in full as 2000 and 3, "three zeros" as no figure at all.
*Found by* reading every line it rang for before doing anything about one of them.
*Mended:* a figure said in several words is one figure (`number_at`). And the reading
is tried whenever the voice is checked (`tools/check_voice.py --try`): thirty texts it
has to bring to the same words, and nine pairs, of which it has to ring for four and be
quiet about five. Of the seven lines that were left, two were said another way and
heard again, and five were read and written down with the reason
(`assets/voice/by_ear.json`).
*Rule:* a check that rings for nothing is switched off in the head of whoever runs it
long before anybody switches it off in a file. Its false alarms are faults of the same
rank as what it misses, and it gets tests of its own for both.

**135. A sum that was never finished.** A sheet is written line by line as its steps
are said, and each step carries how many lines stand on it then. In four lessons of
0.1.17 the last line was written by no step. Two never came to it. Two counted their
lines from nought: what was said was one line ahead of what was written all the way, and
the sheet of the intercom ended on "800 times" while the voice was at the two resistors
that make it.
*Found by* the mend of 133: counting the lines of the sheets, the count did not agree
with what the steps asked for.
*Mended:* the steps carry the right counts, and
`every_line_of_every_sheet_is_written_by_a_step` holds every lesson to it: a sheet is
written to its last line, and never goes back.
*Rule:* where a number says how far a thing has come, a test follows it to the end. And
a fault that is found is a reason to look for its neighbours with the same lamp.

**136. A decision that two checks held, moved in sight of one.** Two circuits of 0.1.17
are made of nothing but the parts of 0.1.0, and a test says that such a circuit is open
to everybody: the lock follows the parts. So they were opened, and that test passed. Two
other checks hold somebody who is not signed in to the 25 circuits of the first Kislap:
a test in a real window, and the step that looks at the program that is handed out.
Both run only in the full check, and nobody looked for them.
*Found by* the full check, an hour of it: three steps failed for this one cause. It did
what it is for.
*Mended:* the two say 27 and name the two circuits, and what was decided is said to the
one whose decision it is (`docs/NEXT.md`).
*Rule:* a number that is somebody's decision is held in more than one place on purpose.
Before it is moved, every place that holds it is looked for, and the one who decides is
told, not only the tests.

### 0.1.20, 12 December 2026

**162. A number times a ratio and divided by it again is not the number.** A regulator that
moves by a share of its output was first written as the output times the bow at its
temperature, divided by the bow at 25 °C. At 25 °C that is the output times a number and
divided by the same number, and it did not come out as the output to its last place. The
test that says a part is what its sheet states at 25 °C, to the last bit, found it. The ratio
is worked first now, and a ratio of a number to itself is one. What is to be kept: where
"nothing changes" is promised to the last bit, the sum has to be written so that nothing
is what it does.

**163. A pattern that put a new field into every amplifier also matched one that had none
to put it into.** The model of an amplifier got one field more, and a pattern added it to
every place where a model is written out. One of those places ends in `..base`: it takes the
rest from another model, and a field written after that is no Rust. The build said so at
once. What is to be kept: a change made by pattern is read back place by place before it is
built, and the places are counted first.

**164. Two commands in one job, and what the first one said was gone.** A job was started as
one command and then another, joined by `&&`, with what they print sent to a file. Only the
second command's words reached the file. When the first failed there was no file at all,
and nothing to read. One job is one command. A setting that a command needs goes before it
with `set`, which says nothing and cannot fail.

**165. A test read eight pins that were not in the circuit, and blamed the program.** A PIC
was to show on port B what a sensor answered. The test read 0 where 104 was expected, and
0 again where 255 was expected with no sensor at all, which no fault of the bus could give.
The program was right, and the chip ran it. A pin of a chip with nothing joined to it is
left out of the circuit, to keep it small, and the test read the voltage of eight such pins:
nothing. Each pin has 10 kΩ to ground in the test now, as a real one would have a light. What
is to be kept: when both cases of a test fail alike, what they share is at fault, and that
was the reading and not the thing read.

**166. Eighty-three results were filed under "ran out of time" for two passes, and nobody
asked which test was being waited for.** The tool that changes the solver has three answers,
and the third was counted as if it were a kind of weather. Its logs name the test that had
been running for more than a minute. One test was named in 168 of them. It gives the solver
ten million steps, and a change that breaks a model makes its circuit crawl through all of
them at the smallest step. Every simulator of a test has a patience now, and that test
fails in a moment where it used to be waited for (`docs/RESEARCH.md`, 22.2). What is to be
kept: a count that stays the same from run to run and has no reason beside it is a question
that was not asked.

**167. A function could be emptied and no test said so, because inside its own crate it does
nothing.** `SimOptions::checked` gives the options of a test: the usual ones, with every
matrix looked through. The tool emptied it, and every test passed. Inside the crate the
usual options already look, by a switch that is on while the crate tests itself, so there
the function is the same as the default. It exists for the other crates, where the switch is
off. Its test stands where they stand now (`crates/kislap-sim/tests/options.rs`). What is to
be kept: a thing is tested from where it is used.

**168. A search for a word through the whole folder ran for two minutes and found nothing.**
The folder that builds are made in holds some hundred thousand files, and a walk through
everything walked through those. Git knows which files are the project: it is asked now, and
answers in a second.

**169. Two jobs shared the computer, and the quiet one was counted as slow.** The tool that
changes the solver ran in the background, at the lowest priority, while other builds ran in
front. A run of the tests that takes five seconds then took longer than the tool waits, and
the change was filed as one that ran out of time. Four marks were kept of when a build began
and ended, to know which results to doubt, and the run was begun again once the patience of
166 was in: a run that ends in a moment is not caught out by a wait.

**170. A level without the speed of the meter that read it.** Two papers give how loud a
clap of the hands is at 60 cm. Neither says how fast its meter was, in the text that can be
read, and a clap is over in a few thousandths of a second: a meter with a slow needle shows
a tenth of what a fast one shows. So the figure of Kislap could be placed beside theirs only
with an "if" (`docs/RESEARCH.md`, 24). What is to be kept: a measured figure is a number, a
unit and how it was read, and without the third it is held against nothing.

**171. The lesson of 169 was written down in the morning and broken before noon.** The tool
that changes the solver ran in the background again, and a build of the application was
started in front of it, at the usual priority. For five minutes the quiet job got no
processor at all, and three of its changes were filed as ones that ran out of time: one that
turns a product into a sum, which every test of that function notices in a moment. A lesson
that depends on remembering is not kept. What runs beside the quiet job is started at its
priority now, so that the two share and neither starves, and every result by the clock is
run again by itself at the end, before it is counted.

**172. A job was named after its own script, and wrote over it.** The helper that starts a
job writes a file of that name to start it with. A script of the same name lay in the same
folder: it was replaced by a line that calls the script, which was now that line. Windows
said the file was in use, and nothing ran. What is to be kept: what a tool writes is named
by the tool, and the name of a job belongs to it.

**173. The second opinion would have passed on one circuit.** It failed when a circuit
differed, and when no circuit at all could be held. Between none and all there was no
floor: a change that made every bench say "a hand was on it" would have left a dozen
circuits held, all of them agreeing, and the step would have said so in good faith. The
regular check asks for 2000 now, of the 2403 there are (`--least`), and the tool was tried
on sixteen with a floor of a hundred: it fails, and says why. What is to be kept: a check
says how much it looked at, and somebody who knows how much there is holds it to that.

**174. A test written for a change was tried against that change, and that is new.** Until
now a change the tests did not notice got a test, and the test was believed. In this pass
each such change was put back behind a switch in a copy of the crate, and the tests were run
with one switch on at a time: without a switch all pass, and with each switch a test written
for that change fails. Eleven tests were tried that way at first and none had missed; by the
end of the pass it was every test written for the 45 changes of the aimed run that are held
now. Then the tool was asked itself. In a fresh copy of the tree it made again all 65 changes
it had found unnoticed, and it notices the 45 and not the 20 that had been read as equal
cases or as borders nothing stands on. None of that is a reason to stop looking: a test that
passes with and without the fault it was written for is the kind nobody finds later.

**175. An hour of silence from a tool that was doing its work.** The soak prints a round
that fails, and a table at the end. A hundred rounds of the solver are an hour, and for that
hour nothing told it from a tool that hangs: how far it was had to be worked out from the
processes it started. It writes how far it is after every round now. What is to be kept: a
tool that runs longer than a glance says how far it is, where a glance can find it.

**176. A test that held the computer to a speed.** `the_chip_runs_faster_than_a_real_one`
asked that three programs run on the chip of a board at more than 1.3 times real time, by
the clock on the wall, at the best of three runs. It passed at every check, and it failed
in ten of the twenty-three rounds the soak ran of it: nine on a computer made busy on
purpose, and one with nothing going on but the other tests of its own crate, thirty-two at
a time. The chip had not changed. The test measures slices of a hundredth of a second of
the chip's time now and keeps each slice at its quickest, which a busy computer does not
stretch (2.6 times real time where the clock on the wall said 1.9), and it has a step of
the check to itself, `speed`, run while nothing else is. What is to be kept: a test that
asks the clock on the wall asks the computer. Where the question is about the program,
measure what a busy computer cannot take away; where it is about the computer, ask it alone.

**177. Two long jobs side by side, and both the worse for it.** The soak of the second
crate ran beside the tool that changes the solver. The soak runs at the usual priority and
makes the computer busy on purpose; the other runs at the lowest. For half an hour the
quiet job did a quarter of its work (0.9 changes a minute where it had done 3.7), two of
its changes were filed as out of time, and a round of the soak took seven minutes. Each job
was right by itself; nobody had worked out what the one does to the other. The soak was
stopped, since it had found what it was looking for, and is run by itself. What is to be
kept: before two long jobs are started together, what each takes from the other is worked
out, and a job that loads the computer on purpose runs alone.

**178. Three changes that changed nothing were one rule that did nothing.** The rule that
says whether a signal goes up or down a ramp asked that its usual step be more than a
thousandth of its swing over a period. That line could be changed in three ways without a
test noticing, and 60 000 signals made up for the purpose told none of the three apart: it
read like three equal cases. It was a rule that is true of nearly every signal there is.
Read for what it was meant to say, it let through the three levels of a motor on pulses,
each sinking by a thousandth of the swing while it lasts, and the oscilloscope called them a
sawtooth. The rule says what was meant now: the steps of the usual size, added up, carry the
signal across half its swing in every period at the least. Creeping levels are a periodic
wave again and every signal of the tests kept its name. The thirteen changes the tool can
make to the new lines were made as well: eleven were noticed, one does not build, and the
one that was not noticed got a test. What is to be kept: where every change to a line
changes nothing, the line is read for what it does before the changes are called equal.

**179. What exists for the tests stood among the changes to the solver.** A test can tell
the solver now that one stage of a step cannot be solved, to try what it does then. The
lines that listen for that were written into the function that solves a stage, and the tool
that changes the solver counted seven changes to them among its 3462: changes to a fixture
of the tests, which a run would have spent its time on and a count would have taken for the
solver's. They stand in a function marked as being for the tests now, which the tool leaves
alone, and the count is 3455. What is to be kept: what is there only for the tests stands
where the tools can tell that it is.

**180. A job that had ended was waited for.** A file of commands that is started from
another without `call` does not come back to it. The line after it, which writes down how
the job ended, never ran, and the helper that waits for that line waited seven minutes for
a job that had been done in three, twice in one afternoon. What is to be kept: a file of
commands is called and not started, and a wait that ends by the clock says so.

**181. A question that could only be answered one way.** `docs/NEXT.md` ends its lines
the way Windows does, and every file here is kept byte for byte. It was read in the way
that turns those line ends into plain ones, and then asked whether it had any of the
other kind, which a file read that way never has. It was written back with plain ones:
three and a half thousand lines changed that nobody had touched. The size of the commit
gave it away ten minutes later, 3535 lines taken out where three hundred had been
written, and the file was put back. What is to be kept: a file is read as the bytes it is
before it is asked how its lines end, and a commit is looked at for its size before it is
believed.

**182. The step that counts the tests did not know a test that is meant to panic.** The
harness writes such a test as `test name - should panic ... ok`. The reader in
`tools/tests_ledger.py` looked for a name with three dots straight after it, found
neither of the first two such tests of Kislap, and said that no step had run them. It
erred to the safe side, and it cost one run of the whole check. Had it read the other
way, a failure as a pass, nobody would have been told. What is to be kept: a tool that
reads what another program prints is tried on every form that program has, each time it
is used, and not only on the forms that were in the logs the day it was written. The
reader has such a trial now (`MADE_UP` in the tool): a test that passes, fails, is left
out with and without a reason, is meant to panic and does or does not, prints before it
ends, and is cut off. The reader as it was fails that trial on two lines.

**183. A remark of clippy that waited an hour and a quarter to be heard.** A test written
in this pass compared a truth with `true`. Clippy remarks on that, and the count stood
one over what may be. The step that counts takes a minute and a half, and it is the
fifteenth of the whole check: it spoke 73 minutes in. What is to be kept: the steps that
judge what was written and take a minute are run by themselves before the whole check
is started, `tools\check.ps1 -Only style,docs,words`, and the whole check is for what
only the whole check can find.

**184. A test that gave a script four keys and looked after half a second.**
`a_part_is_copied_pasted_and_made_again_with_the_keys` hands the application a row of
things to do, and then watched it for half a second by the clock on the wall. On a busy
computer that is fewer frames than the row is long: the last key had not been pressed
when the test looked, and a part was missing. It had passed in every run of the check.
It failed twice running on the evening the whole check had passed, when the unit tests
were run again for another reason (185). What is to be kept: a test waits for the thing
it waits for, the script to have nothing left or the circuit to have got through its
time, and never for seconds on the wall. And a test that has passed a hundred times on
quiet evenings has said nothing about a busy one. The sources of the application wait
by the wall in 230 places, most of them to let a picture be drawn. They have not been
read one by one, and the tests of the application have not been run a hundred times.

**185. One step in sixteen million.** The books of the first whole check counted
16 255 581 steps and those of the second 16 255 580, of the same tests on the same code.
The same tests take the same steps, to the last one, so it was looked into. One test's
board asks the computer the hour and writes it on a display: what it sends depends on
the hour, and the steps with it. That test held the bar of the seconds against the hour
the board had said a moment before, and the two are a second apart at times. Across the
turn of a minute that is 118 points and not two: the test would have failed whenever a
minute turned in the moment between the two, which is rare and not never. It knows the
turn of the minute now. What is to be kept: a figure that should be the same in two
runs and is not is a question, however small the difference. The step `laws` asks it
at every run now: it keeps the books of the run before, and says which tests took
another number of steps than they took then. At its first run it named a second test,
the one that runs every circuit Kislap comes with: the board with the display is among
them.

**186. A test that said the computer was too busy, and was right.**
`what_switches_too_fast_to_follow_is_read_as_a_meter_reads_it` watches a motor on pulses
for two seconds by the clock on the wall. Since 0.1.18 it says how many pulses the
circuit got through in that time, and stops below five to a mean, because there is then
no mean to hold. On the evening of 184 the circuit got through two and a quarter, a
ninetieth of its pace, and the test failed with those words. Nothing in Kislap was wrong
and the test said nothing false. A check that fails because the evening is busy is
still a check that failed, and one that fails for no fault is soon not believed. The
test watches again now, eight times at the most, before it says so. What is to be
kept: what a test needs of the computer and what it holds of the application are two
things. The first may be waited for and tried again. The second may not be tried again
at all, or a test that fails one time in three is made to pass.

**187. What is new was counted from the version before, and the Store has another.** The
listing said what was new in 0.1.20 since 0.1.19. The Store has 0.1.9, for ten versions were
packed and passed over, and whoever gets the update gets all of them at once: forty-six
lessons, the parts of the club, a quarter of the memory. Two more boxes of the listing had
changed since 0.1.9 as well, the description and one feature, and the page of the update
said that nothing but what is new needed a change unless the table of `store/README.md`
said so. The table did not say so, because every version had been held against the one
before it, which was never sent. It was seen on 13 December, when the owner asked whether
the update was ready, and not by a check. Since then `store/SENT.md` keeps the listing as
it was last sent in, box by box and picture by picture; the page is held against it and
names at step 3 every box that is no longer as the Store has it; and `tools/docs_check.py`
stops when what is new does not name the version the Store has, or when the table and that
paper disagree. The screenshots were not taken again: the first shows the version and the
number of lessons of 0.1.9, and taking them fills the owner's screen, so it waits for his
word. What is to be kept: what goes out is held against what is out there, and never
against the last thing that was made. A note that somebody has to remember to write is
not a check.

**188. A title taken for a file.** The page of an update tells a box that takes a file
from one that takes words by the name of the box: "Trailer Kislap-trailer.mp4" is a file,
and so, by its first word, was "Trailer title". The page said of the title "add this file"
and gave a path that does not exist. It was seen because the page was read after it was
made, and before it was given to anybody. A file is told by its name now, which has a dot
in it, and the page tries itself on a made-up trailer with a title each time it is made.
What is to be kept: what a tool makes is read before it is handed on, the first time it
makes a new kind of thing above all.

**189. A picture of the page that was not the page.** The website was photographed by a
browser that shows no window, to see it at three widths. Asked for 390 dots, the picture
came back cut off at the right: that browser lays a page out no narrower than 500 dots and
cuts the picture afterwards. Twice more the narrow page came back dim, its numbers at
nought and nothing risen, taken before the page had drawn a second time. With a fresh
folder for the browser and every stage of the drawing run before the picture, it came back
whole; which of the two it was, was not found out. None of it was a fault of the page, and
each looked like one. What is to be kept: a picture taken by a tool says first what the
tool did. A width the tool can really have, a fresh start for every picture, and a second
picture before a fault is believed.

### 0.1.19, 12 December 2026

**142. A default moved a figure a quarter of a decibel.** Radios got a place on the ground,
and an antenna ten metres up until it is put somewhere else. A test of a LoRa link that
had read 12.0 dB under the noise now read 12.25 dB: on that link the curve of the earth
takes a quarter of a decibel, and before 0.1.19 nothing took it. Nothing was wrong, and a
test said so by failing, which is what it is for. The figure was changed with its reason
beside it. What is to be kept: a new law arrives with a default, and the default is a
change to every circuit that never asked for the law.

**143. A figure credited to a sheet that the sheet does not hold.** `docs/RESEARCH.md`, 15,
said the chart of the 9 V block read "about 600 mAh at 25 mA, 480 at 100 and 300 at 300",
with the address of the sheet beside it. The chart ends at 50 mA. The three figures were
written from the memory of charts like it. The model of 0.1.18 was fitted to them, a table
compared the model with them, and a text in the application repeated them. It was found
when the sheet was fetched again to fit the new law of 0.1.19: read off the drawing itself
(the lines of a chart are numbers in the file) it gives 603.7 mAh at 10 mA, 565.0 at 25
and 445.0 at 50. Mended: the figures, the catalogue (0.62 Ah), the texts and the tests;
and `tools/cells_second.py` keeps every figure with its page and the SHA-256 of the file
it was read from. The rule: a figure with a source beside it was read from that source in
the same sitting, or it says that it is remembered.

**144. A log that held only what the last command said.** Three commands were started as
one job, joined so that each runs if the one before it passed, with what they said sent to
a file. The file held the last one only: a redirect belongs to the command it stands
behind. The first two could have failed unseen. They had not, which was luck and not a
check. Now the commands of a job stand in brackets, and the file is looked at for the words
of each.

**145. Run until a moment, and the circuit stands a little past it.** The test that a
circuit made a thousand times slower does the same a thousand times more slowly failed by
a few percent. `run_until` takes whole steps and stops after the one that passes the
moment, so the two circuits were read at moments that were not the same share of their
time. The solver was right and the test was not: both are now read in the middle of a step
that is set for it. The application asks for a stop wherever it needs one (`set_stop`),
and always did.

**146. The formatter is not the style of the house.** `cargo fmt` was run once on a file
that was being worked on, and rewrote most of it: long lines are kept long here, and it
breaks them. It was undone before anything was committed. It is not run. A new line is
matched to the lines around it by hand.

**147. A method that only the tests used.** `Doc::device` was written for a test and stood
in the program. The build of the program, which allows no warning, said that it is never
used. It is now built for the tests only. A warning in the build of the tests is not seen
by that step: the two builds are different programs.

**148. A circuit that stood still went on wearing its parts.** The half second after which
a part that is fed the wrong way round ends, and the seconds a part may carry too much,
were counted by the clock of the window. A circuit that was paused, or run a thousand
times slower, burned its op-amp while nothing in it moved; one run fast could outlive what
should have ended it. They are now counted on the clock of the circuit, a quarter of a
second at the most for one frame, and a test holds a paused circuit to wearing nothing.

**149. An op-amp with too little supply stood outside its supply.** A part that loses 1.5 V
at its upper rail and reaches its lower one (an LM358) rested half way between where its
output would stop on either side. On less than 1.5 V that is below ground: on 0.6 V its
output stood at -0.43 V, with nothing in the circuit below 0 V. No sum had asked: every
op-amp in a sum has supply to spare. It was found by trying each op-amp of the solver on
nine supplies from 0.6 V to 30 V, with five voltages at its input, following and comparing,
and asking only that the output stay between the rails. It now rests just inside the
nearer rail.

**150. Two halves of a model that did not meet where they join.** The same sweep, on a 741
on exactly 3 V, which is exactly what it loses at its two rails: the books of the circuit
rang, with two thirds of what flowed at the node inside the part unaccounted for. With
supply to spare the node is held at the end of its swing by one conductance, with too
little by another, fifteen times weaker. On exactly 3 V the last bit of a sum decides
which half is asked, the equations were written by one and the books kept by the other.
Two 1.5 V cells either side of a 741 are that supply, and students build it. Both halves
now hold the node by the same conductance and at the same place where they meet, and a
test holds a hair more supply and a hair less to the same answer.

**151. A try that was taken for the answer across a bend.** The same sweep, an LM358 that
follows a step to 8.4 V: at the moment it comes out of slewing, 0.4 % of what flowed at
the node inside it was unaccounted for, four times what the books allow. A solving is
taken for settled when no node moved by more than a thousandth of its voltage: seven
millivolts at 8.4 V. The input stage of an op-amp runs out over fifty millivolts, so
across seven its current is not the straight line the try took it for. The solver now
asks the input stage too: how far what it gives at the new try lies off that line. It
costs one solving in a hundred on that circuit and none on four others that were counted.

**152. A page written from another, and the other had moved.** The sheet for a real bench
(`docs/BENCH.md`) takes what Kislap shows from the page of sums. It named "a fresh 9 V
block, 9.6 V with 1.7 Ω inside it"; the page of sums, written again, said 9.72 V. The page
in the folder was still that of 0.1.18: a tool writes it from what the tests print, and it
had not been run since the cells changed. The step `byhand` of the regular check would
have said so an hour later. The check of the sheet said it at once, on its first run. The
sheet now finds a row by the part of its name that holds no figure of a model.

**153. A window on his screen.** A job of an hour was started by hand, another way than
every job before it, and without a console of its own. Windows gave it one: a black window
opened over his work and took the keyboard for half a minute, until it was killed and
started again hidden. There is one way to start a job here (`start`, which hides it), and
it is the only one.

**154. An answer that a search gave, and no sheet holds.** Asked for the gain of a 2N3904
at 10 mA "as its sheet has it", a search answered 70 to 300 and named no sheet for it.
Asked when ITU-R P.526-15 was approved, it answered 2013; the first page of the
recommendation, which was in the folder, says 10/2019. Neither went into a page. What a
search says is where to read, as memory is (143). The sheet for the bench says of the
gain only that it differs by a factor of three from piece to piece.

**155. A figure he had seen on his own screen moved, and nothing said so.** His comparison
with another program ended in a line of the page of sums: wired as in his picture, with its
two supplies changed over, the amplifier gives 28 mV, the figure he saw. The mending of 150
holds an op-amp without room to work fifteen times more firmly where it rests, and that line
gives 3 mV since. The sum allowed 50 mV, so no test failed. The page was written again for
the 23 new sums, and the row changed among forty others. A comment in the test went on
saying "it gives the 28 mV again". It was found by holding the page of 0.1.19 against the
page of 0.1.18 figure by figure, which nothing did before. A second came out with it: a coin
cell that lasts 1240 h where it lasted 1242 h, because a cell now loses a hundredth in a year
on the shelf. Both figures are right. Neither move was known. The tool that writes the page
now refuses to write it over a figure that moved without a reason on record, and the regular
check holds every figure of a run against the page (`tools/sums-moved.txt`).

**156. A branch that no part on the shelf can reach.** Where an op-amp without room to work
rests has a branch for a part that loses more at its lower rail than at its upper one. None
of the three on the shelf is such a part, and the one test that made one tried it on one
supply. A minus made a plus in that branch showed on a band of supplies four millivolts
wide and nowhere else. 122 changes aimed at the new code found it, and another under two
millivolts of supply. The function is now asked on every supply from nothing up, a quarter
of a millivolt at a time, for five parts, and is held to what it is for (inside the supply,
a push away from either rail, no step, and the mirror of itself upside down), not to its own
lines.

**157. A name used twice in one function.** The tool that writes the page of sums got a
function called `on_page`, and its `main` already had a list by that name. The list hid the
function, and the first real run ended in an error after four minutes of tests. The rule
itself had been tried on a dozen figures and was right: that trial never went through
`main`. A new path of a tool is run once from end to end, on the smallest input there is,
before a long job is put in front of it.

**158. Two tests that passed only on a computer with nothing else to do.** The whole check
was run while somebody worked at the computer, and two tests failed that pass every time
when nobody does. One asks a board for a page as a browser does, runs the boards for a
second of the circuit's time and then reads the answer to its end. What a browser sends
comes through the network of the computer, a moment later by the clock on the wall. On a
busy computer the board had not answered and closed the line when its second was over; the
boards were run no more, and the test sat reading a line on which nothing more could come,
until it gave up after five seconds. The other closes the switch of a rectifier and asked
that the scope call the generator a sine all the while, for four seconds by the wall. The
capacitor fills in the first rise that reaches it, through the two ohms inside the
generator, and that one period is not a sine: whether it was among the periods the scope
measured depended on how fast the frames came.
*Found by* the regular check, and by reading what each failure said: a line that timed out,
and "A repeating signal" for four tenths of a second.
*Mended:* `answered` in `esplive.rs` runs the boards a twentieth of a second at a time and
takes what has come after each bit, until the board has closed the line. Seven requests in
four tests go through it, and what a servo or a second board needs after the answer is
counted from the answer. The test of the scope waits by the clock of the circuit, and says
what may be heard in each stretch.
*Rule:* 137 said that a circuit is given its own time, and that was applied to the tests
that wait for a circuit to settle. These two waited for something else that takes time: a
line of the network, a name on a screen. Whatever a test waits for, it asks whether the
thing has happened. It does not count on a stretch of time being enough.

**159. The scope called one signal two things by turns.** The test of 158, written anew,
printed what the scope said once the switch was closed: a sine, a repeating signal, a sine,
a repeating signal, eight changes of name in three seconds. With its tops pressed down by
the capacitor as it fills again in every period, the generator is six hundredths away from
a pure sine, and six hundredths is where a sine ended. What is measured moves a hair from
one frame to the next, and the name went to and fro with it, for as long as anybody
watched. The old test did not see it: it closed the switch as soon as the circuit was made
anew, and in the four seconds it watched the name happened to stay on one side.
*Found by* a test that printed what it heard, and did not only say yes or no.
*Mended:* a signal on a border keeps the name it came with. One that was called a sine
stays a sine up to seven hundredths, and one that was not becomes one below six
(`analyze_after` in `signal.rs`; the scope remembers what it called each trace). A test in
the solver moves a signal a hair to either side of both borders forty times and counts the
changes of name. One in the application runs every circuit that comes with a probe on it,
and lets no signal be called two things by turns.
*Rule:* where a measure is cut at a border, something will sit on the border. A name that
is shown to a person has two borders, one to get it and one to lose it. And a test says
what it saw: a yes had hidden this since the test was written.

**160. A window was made larger in the middle of a wire.** One of the tests that work the
real window built its LED circuit with nine wires where eight were asked for. The picture
it kept showed a window that filled the screen, and it opens at 1280 by 700: somebody at
the computer, over whose work it had come up, had made it larger while the script was
drawing the last wire. A click of a script was aimed once, when its command was read, and
landed three frames later on the same spot of the screen. In between the view was fitted
to the new size of the window, and the spot was one step of the grid beside the place.
*Found by* the regular check, and by what the test had written down: a ninth wire from
(−6, 4) to (−7, 4), and a window of 1366 by 705.
*Mended:* three things. A script asks where a place is in every frame that has to do with
it: the pointer is sent there until it has stood on it for a frame, and the button goes
down only where the place still is (`Script::next`). The view is not fitted while a button
is held on the sheet, nor in the frame it goes down or comes up, and that holds for a
person's own click as well. And the windows of the tests are made off the edge of the
screen and are not the window in front (`--aside`), with the keyboard of whoever sits
there kept out of a run that a script works: they are in nobody's way, and nobody is in
theirs. A test changes the size of the window at each frame of every click in turn, and
builds the same circuit each time.
*Rule:* what is aimed in one frame and done in a later one is aimed again when it is done.
And a test that needs the screen to itself does not get it on a computer somebody uses:
it is taken out of their way, not hoped to be left alone.

**161. A crate was taken back by its authors, and one failure hid fifteen tests.** Between
two runs of the check `owned_ttf_parser` 0.25.1 was taken back: its authors say that a
field it left open let a font be moved while parts of it were still in use. The check held
the crates against the list of RustSec and said so, and 0.25.3 with `ab_glyph` 0.2.33 take
their places in `Cargo.lock` (0.25.3 alone does not build with the `ab_glyph` there was).
In the same run cargo stopped at the first crate with a failing test, so the two failures
of 158 kept the fifteen tests of Kisla's crate from being run at all. The step that counts
every test said so, "was not run by any step", which is what it is for.
*Mended:* the units are run with `--no-fail-fast`.
*Rule:* a check that stops at the first thing wrong says less than it knows about the
rest.

### 0.1.18, 11 December 2026

**137. Three tests failed in three runs, a different one each time, for one cause.** The
tests that look at the application give a circuit seconds to settle: a lamp warms up, a
motor gathers speed, a figure becomes a mean. The seconds were those of the clock on the
wall. On a computer that was half taken by other work the circuit got through a fifth of
its own time in them. So a motor was "settled" while its current still fell by a tenth, a
filament was read at twelve resistances in two seconds, and each time the whole of the
tests was run another of them failed.
*Found by* running the whole of the tests three times while the computer was busy, and by
reading what each failure said: 43 pulses where 200 are due, a filament still at a third
of its heat.
*Mended:* `Stage::settle` in `looks.rs` waits until the circuit has got through its
seconds on its own clock, for no longer than eight times as long by the wall, and the
tests that wait for a circuit use it. The test of the motor holds its current steady as
well as its voltage before it measures.
*Rule:* what is waited for is what is counted. A circuit is given its own time, not the
time of whoever watches it. One test that fails now and then is looked at with its
neighbours: here three had one cause, and widening each would have hidden it.

**138. A cell that was empty went on giving.** The first model of a cell ended its table
at the voltage where its sheet stops counting, 0.8 V for an alkaline cell, and held that
voltage for ever. A 9 V block with nothing left in it lit an LED at 4.8 V for as long as
anybody watched.
*Found by* thinking the circuit that was to show it through to its end before drawing
it: "and then the light goes out" had nothing in the model that would make it so.
*Mended:* past the share its sheet counts a cell has 3 % more, over which its voltage
falls away (`CELL_BEYOND`), and a test runs a coin cell until nothing comes out of it.
*Rule:* a model of a thing that ends is run to its end, and past it.

**139. The window of the look was full, and what was found in the second look was not a
fault.** The tests look at every circuit in a window so tall that the whole list of parts
is in sight. Eight tiles more, and it was not. The test said so, for every circuit, as it
is meant to. It then looked at all 67 circuits a second time at once, as it does where a
fault was seen, and on a computer that busy one panel jumped.
*Mended:* the window is 4800 high where it was 4400. The second look stands as it is: it
is for one circuit with a doubtful reading, and 137 is what makes it safe for many.
*Rule:* when a check fails for every case alike, the cause is one thing next to the
check, and what else it reports in that state is read with care.

**140. A slider said 100 % beside a sentence that said 79 %.** The panel of a cell had
"How full" as what is set on it, and under it "79 % of what it holds is left" as what is
measured. Both were right: one is how full it was put in.
*Found by* looking at the picture of the panel, not by a test.
*Mended:* the setting is called "Starts at", and there is "Put another in" for a cell
that is spent.
*Rule:* what is set and what is read are never called by the same words.

**141. The computer ran on its battery while a check ran on the computer.** The tests
were slow all afternoon, and it was put down to other programs. The laptop was on its
battery, at 7 % with twelve minutes left when that was seen, in the middle of work on
batteries that run down.
*Found by* the title of a window: "Your battery is running low."
*Mended:* the work was put on a branch and pushed at once, and nothing long was started
until the computer was fed again.
*Rule:* before a check of an hour is started, how the computer is fed is asked
(`Win32_Battery`), and a slow computer is asked why before the tests are blamed.

### 0.1.5, 6 to 8 December 2026

Shorter, from the notes of those days.

- **The check on GitHub could not be read at all.** A command in the workflow ended in
  the names of tests, which end in colons, and a line of YAML may not. *Rule:* a command
  with a colon in it goes on a line of its own, under `run: |`.
- **The light of three lessons was left on "Values"** after the place where the part
  number is chosen had moved to a heading of its own, "Which one". Nothing tied the words
  of a lesson to where its light was. *Rule:* when a part of the screen moves, search the
  lessons for its name.
- **A date was a day off**, taken by the clock of Greenwich in a tool that names files by
  the day. *Rule:* a day is a day in the place where the person is.
- **A name used twice in a tool** (`place` for a function and for a variable in the same
  function) made the tool fail far from the cause. *Rule:* one name, one thing.
- **`powershell -File script.ps1 -Only a,b`** hands the script one word, "a,b", not two.
  The check ran nothing and said all was well. *Rule:* a script that is given a list
  splits it itself, and says what it ran.
- **GitHub's own service was down for an hour**, and the failed check looked like a fault
  of Kislap. *Rule:* read why a check failed before mending anything.
- **The history was squashed** before the repository was made public, because the old
  commits held the owner's private sketches. It is kept in a bundle that is never pushed.
  *Rule:* what is public is public for ever: look at all of it first.

## What went well, and is to be done again

**Reading a frame as a list of shapes.** The application is drawn without a window and
the list of what would be painted is read: every piece of text, where it stands, what it
is cut to. It needs no graphics card, runs wherever tests run, and each kind of fault is
one small function. This version added to it without changing its plan: words cut at the
foot, a page read to its end, pressing. Every fault in the first part of this file was
found by it.

**The simulator as the answer key.** A practice problem is a circuit and a hand method,
and the test runs the circuit. All 29 new problems were wired right the first time,
because the test names the leg that hangs loose and prints, for every problem, the answer
by hand beside what the circuit gives. Twenty-nine circuits were checked in one run of
four hundredths of a second.

**Working the sums by machine before they are written.** Every number of the new lessons
was worked out in a script first and typed from its result. The test that works them again
then found no wrong sum among the 248 new ones.

**A test that says everything that is wrong, not the first thing.** Two tests stopped at
the first failure. Changed to gather all of them, one run showed every circuit that was
off, and the work was one round instead of ten.

**Counting from the other end.** Cargo is asked which tests there are; each has to be
found, by name, in what the check printed, with "ok" after it (`tools/tests_ledger.py`).
A test that is left out of a command is named. The ledger, `docs/TESTS.md`, is written by
the same tool, with a section "What no test checks", so that a green check is not taken
for more than it is.

**One door for everything that reaches outside.** The windows of Windows in which a file
is chosen, the compilers, the network: each goes through `outside.rs`. That is what made
it safe to press every button with nobody at the screen. A test reads the source and
fails if anything goes round the door.

**The longest case is added with the feature, not after the complaint.** The name of a
member can be sixty letters. The page of the club and the home page of a member with such
a name were added to the pages that are looked at in the same change that brought the
name, and the line "Signed in as ..." was told to wrap before it ever ran out of its page.
Entry 1 of this file was the same kind of line, found a version too late.

**What was already there was used.** Kisla had 148 films of what she does, each with a
name. The home page asks for them by name, and a test holds every name it uses to the
list: the page got its life in an afternoon because the films were made as data.

**Two tests that look at the same thing in different ways.** The pages are read by one
test in the window somebody has, and pressed by another in a window so tall that nothing
scrolls. Each found what the other could not see: entry 15 lay exactly between them. Where
a thing matters, it is worth looking at twice, differently.

**A count in what is written, kept by a test.** The README said "a hundred and fourteen
lessons" for two versions too long. It now says how many there are, and a test reads the
README and `docs/LESSONS.md` and compares every count with what there is, shelf by shelf.

**A way to look, left in the tests.** `KISLAP_LOOKS_SHOW` set to the name of a view
writes that view out line by line; `KISLAP_LOOKS_PAGE` and `KISLAP_LOOKS` narrow a run to
one page or one lesson; `KISLAP_LOOKS_WORDS` says where some words are written in every
frame that is read. Each was written to find one fault and kept: the next fault is
found in a minute instead of an hour.

**The voice is made only for what changed.** A recording is kept with the words it was
made from. 252 new steps were spoken in two hours while the other work went on, and a
test holds every step to a recording of exactly its words.

**Building beside the owner's Kislap.** Everything is built into `target-next`. The
Kislap the owner runs was never touched, and the one that is packed is built last, without
what the tests need.

**The whole check, run again when nothing had changed.** It had passed, and it was run
once more before the package went anywhere, only because a sentence of a README had been
touched. That run found entry 23. Tests that go by the clock on the wall see other moments
every time: a second run is not a repetition of the first, and costs half an hour.

**A measure taken where the thing happens.** The parts beside the solver are looked at
after every step of it, however short. What is counted there (how long a TRIAC was on, of
how long from one firing to the next) is exact, costs nothing, and is the same on a slow
computer and a fast one. The application, which looks sixty times a second, is told the
result and does not have to guess it.

**The program looked at from outside.** For 0.1.11 Kislap was read as Windows sees it:
what it holds of memory, its threads and what each takes, the libraries it has loaded.
A few dozen lines of Python ask Windows for all of it. In an afternoon that found more
than any test had: 600 MB held for nothing, three drivers nobody used, a fifth of a
processor spent on a window that was put away.

**Files made wrong by counting, not by lot.** Eleven thousand files with one thing in
each made into nonsense were opened once, to see; 188 of them are opened by a test every
time. Which thing is changed, and into what, is counted out from a number that never
changes, so a file that breaks something breaks it again on the next run, and on every
computer.

**A door with a test on it.** Everything that reaches outside Kislap goes through
`outside.rs`, and a test reads the sources for any other way out. In 0.1.11 the second
start of Kislap was first written where it is used, in `main.rs`; the regular check
stopped at that line, and it was moved to the door, where a test that keeps its hands to
itself can refuse it.

**The slow way kept as the yardstick.** The table of a program (0.1.12) is a second way
of doing what the chip already did. The first way stays in the code, is used for the
instructions that are rare, and is what the table is held to: two chips side by side, one
by each way, everything they have compared after every single instruction of every
program that comes with Kislap, and of six thousand programs of words no compiler wrote.
A faster way of doing the same thing is proven against the slow one, step by step, and
not by whether the lamp still blinks.

**Asking who else leaves the same trace.** The mark of a start that died is also left by
a second Kislap that is still starting, by a number of a program that Windows has given
to another since, and would be left by a fault that is told in a window. Each was thought
of before the first line was written, and each is a line of a test. And what the mark
leads to, a Kislap that draws slowly from then on, says so at its foot and has its way
back in the File menu: what is set aside for good needs a way back that is in sight.

**A rule that became a test costs a minute the second time.** Text for a Rust file was
once more written from a string of a tool that was not marked as raw, and lost the marks
that join its lines (91). In 0.1.14 that cost an hour and was found by a picture. This
time the test that came of it, which reads the source for a sentence with a hole in it,
named the line before anything was built on it.

**A part that says why it did nothing.** A radio keeps what became of the last packet
that passed it, in one of twenty ways, and its line says it in words. That was written
for whoever uses Kislap. It was the first thing looked at whenever a link did not work
while it was being made, and it found 96 by itself.

**The library as the specification.** Three libraries were read before the chips were
written, and each sketch that comes with Kislap is run by a test as its compiler made
it. A register the libraries never touch was left as a number that is kept. What a
library does in an order no sheet shows (96, 102) was found because the library ran, and
not a program written to suit the model.

**A doubt that was turned into a test.** A student said that Kislap and another program
did not agree. The answer could have been a sentence. It was made a test that builds his
circuit both ways and holds 3.98 V and 28.0 mV, and then 483 sums more that hold the
simulator to the textbook. The check found two faults on the day it was written (108,
109), in parts that every earlier test had passed.

**A sum is printed with what it was held against.** Every sum of that check prints one
line: what it is, the circuit, the answer by hand, what was measured, how far apart they
are and how far they may be. A tool makes `docs/CALCULATIONS.md` of those lines, and the
check fails when the file is not what the run printed. Whoever doubts a figure of Kislap
can read the page before reading the code.

**A lesson that makes the mistake first.** The lessons that design a thing choose the
wrong part where people do, and let it fail in the circuit: the board that burns, the
board that starts again and again. Two faults of the program were found that way (110,
111), because a lesson does with the application what a student does with it.

**An alarm that was rung on purpose.** Every new check of 0.1.17 was tried on something
that is wrong before it was trusted on what is right: the books on a cooked figure, the
check of the slopes on a slope a hundredth out, the check of the documents on a link
that points at nothing, the check of the voice on a recording that was changed. And the
mend of 119 was taken out again to see the new law fail: 0.98 of what flowed at the node
was out. Twice a check that was quiet turned out to be looking somewhere else.

**The laws of a circuit, in place of one more sum.** A sum by hand holds one figure of
one circuit. The laws (nothing collects at a node, power is heat and what is held) hold
every figure of every circuit, need no hand, and are read wherever a test runs a
circuit. They found three faults in the solver that 483 sums had not (117, 118, 119).

**A lesson as the test nobody wrote.** The intercom found a fault of the solver (119)
because a lesson does what a student does: it turned the sound up until the amplifier
clipped, on batteries. The touch switch found a leak (127). Writing the lesson is part
of the checking, and the circuit is run before the words are written.

**A figure read off the drawing.** The chart of a sheet is a drawing, and in the file of
the sheet the drawing is a list of points. Read from there, a curve gives its figures to
four places and the same every time; read by eye it gave 550 or 600 for one point (143).
The charts of four sheets were read that way for the cells of 0.1.19, and a tool keeps
the figures (`tools/cells_second.py`).

**A relation in place of an answer.** Nobody knows what three hundred circuits thrown
together at random should show. But any of them drawn in another order shows the same,
made of resistors ten times larger passes a tenth of the current, turned over stands
turned over, made slower does the same more slowly, and solved with half the step is a
quarter as far from the truth. Six such relations hold the solver now, each over hundreds
of circuits that nobody worked out (`docs/RESEARCH.md`, 21).

**Every part of a kind, on every supply.** One sweep that asked one thing (that the output
of an op-amp stay between its rails, on nine supplies from 0.6 V to 30 V) found three
faults in an afternoon that 552 sums by hand had not (149, 150, 151). A sum is chosen by
somebody who knows where the part works. The faults were where it does not, and at the
exact supply where it just begins to.

**A sample that the tests were not written for.** The audit by changes of 0.1.17 looked at
one sixteenth of the solver, and the tests for what it found were written knowing which.
A fresh sixteenth was the fair figure, and it was lower: 193 of 206 changes noticed at
first, where the old sample had ended at all but four. The thirteen that were missed
pointed at a potentiometer nothing held to a figure, the mean of a square wave, and an
optocoupler whose transistor never stood anywhere but on ground.

**One version's page held against the next.** Everything for it was there: a page with 529
figures in git, and the same page a version later. A few lines that compare the two found
two figures that had moved in a version of which every test passed (155). It is the cheapest
check that 0.1.19 added, and the only one that asks what a version did to the figures of the
one before. The regular check does it now for every run, so it does not wait for somebody to
think of it.

**Changes aimed at what was just written.** A sixteenth drawn at random says how well the
tests hold the solver as a whole. It says little about the forty lines a version has just
added, where a fault is likeliest. 122 changes aimed at those lines took half an hour and
found ten that no test noticed (156), each a place where the new code could have been wrong
without a word.

**A check that was run while the computer was in use.** The first whole check of 0.1.19
ran while its owner worked at the computer with five other programs, and that is why it
found what it found: two tests that count on a quiet computer (158), a name that blinked
behind one of them (159), and a click that was aimed in one frame and landed in another
(160). A check that passes only on a computer nobody touches has not been asked much.

**Another program asked the same question.** ngspice was written by other people, from the
same laws. Every circuit the tests of the application ran that it has the parts for was
written down for it, 2403 of them, and the two agree to 27 µV. Four differences showed on
the way, and each was traced to something the two programs are told differently. That is
worth as much as the agreement: a check that found four true differences can find a fifth
(`docs/RESEARCH.md`, 22.1).

**A change that nothing noticed, read for what its line means.** The tool says where a test
is missing. What the line is for it does not say, and that is where the one fault of 0.1.20
was: a rule that could be changed three ways without anything changing was a rule that did
nothing (178). Sixty-eight changes were read that way, one at a time, and each is a test
now, an equal case with its reason, a border nothing stands on, or the rule that was wrong.

**A test tried against the fault it was written for, and an equal case tried before it is
believed.** Both cost a copy of the crate with the changes behind switches. The tests were
run with one switch on at a time. The equal cases were run against 60 000 made-up signals
with both forms of the line in one program, which told seventeen other changes apart up to
39 114 times and the equal ones never. And then the tool was asked again, in a fresh copy:
it notices what the reading said it would, and nothing else (174, and `docs/RESEARCH.md`,
22.3).

**Asking which test was being waited for.** For two passes "ran out of time" was a kind of
result. Reading the logs for the name of the test took a quarter of an hour and gave one
test, waited for 168 times. A patience for every simulator of a test brought such results
from a fifth of all changes to four in a hundred (166, and `docs/RESEARCH.md`, 22.2).

**A page of what every circuit gives.** The sums say that a figure is right; nothing said
that the 1290 figures nobody wrote a sum for are what they were. `docs/FIGURES.md` has them
now, the least, the mean and the most on every wire of the 68 circuits of the menu, and
the regular check holds each run to the page of the version before.

**The tests many times over, on a computer made busy on purpose.** The regular check runs
every test once. `tools/soak.py` ran those of the solver a hundred times, in nine kinds of
round, and none failed. In the second crate it found, within twenty-three rounds, the one
test of the three crates that asked the clock on the wall (176). It costs an hour of a
computer and nobody's attention, and it says how far its answer reaches: rarer than three
times in a hundred, not never.

**A trailer out of the film the application makes of itself.** The Store asked for a
trailer, and nothing had to be staged for it. The application films its own presentation
(`film.rs`, the lesson `showcase`) off the edge of the screen and counts its own time, so
the film is the same on a busy computer; `tools/make_trailer.py` cuts a minute and twenty
seconds out of it where its steps begin and end, and lays tags, a split screen and a card
over that. What is to be kept: a thing that can show itself is worth more than pictures of
it, for the next film costs one command.

**The installer where sending it costs nothing.** The website is on Netlify, which counts
every megabyte it sends against the month, and the installer is 168 MB: a few dozen
downloads would have closed the website until the month was over (`docs/RESEARCH.md`, 4.1).
The installer is a release on GitHub now, and the button of the page asks GitHub for the
file of the newest release, by one address that stays the same. `tools/publish_installer.py`
makes the release where nobody sees it, sends the file, shows the release only then, and
asks for the file by the address of the button to compare its size. What is to be kept: a
thing is kept where sending it is free, and the page is only told where that is.

**An installer tried before anybody was sent to it.** It was run without its windows into
a folder of its own, what it put there was compared with the program it was made from, to
the last byte, and it was removed again: the folder, the shortcut and the kind of file it
had claimed were gone. It took two minutes, and the other way to learn of a broken
installer is from a student.

**Kisla on the page as she moves.** The page showed a sheet of her, standing still. Her own
crate writes every film of hers to pictures; fifteen of them, a row each, are one picture
of 13 KB, and the page steps through a row as the application does. Nothing was drawn for
the website: what moves on it is what moves in Kislap.

## What is still done by eye

See "What no test checks" in `docs/TESTS.md`. In short: whether a lesson teaches well,
what the voice sounds like, colours and spacing, the 3D view on a computer without a
graphics card, and real hardware.
