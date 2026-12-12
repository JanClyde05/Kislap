# Kislap and your privacy

*Kislap 0.1.20. Last changed on 10 December 2026.*

Kislap is a circuit lab that runs on your own computer. It has no accounts of its own, no
advertising, and it does not watch what you do. This page says what it keeps, what it sends,
and when.

## The short of it

- Your circuits and your settings stay on your computer.
- Kislap asks the network for one thing by itself: the list of the Arcade Club, when you
  press "Sign in" on the page of the club. What it sends is what you typed there. What
  comes back is yes or no, and for a member the name the club has for them.
- A sketch of an ESP32 board can reach the internet or your network only after you have
  switched that on.
- Nothing is sent to the person who made Kislap. There is no telemetry, and no report of
  a crash is sent: if Kislap ever has to close by itself, it writes a short note of what
  went wrong on your computer, and there it stays unless you send it.

## What Kislap keeps on your computer

| What | Where |
|---|---|
| Your circuits | The files you save, in the folder you choose (`Documents\Kislap` until you choose another) |
| Your settings: the folder, the files opened lately, sound, the lessons watched, the practice problems solved, the radio bench as you left it | `%APPDATA%\Kislap\settings.json` |
| Your pass for the Arcade Club, if you signed in: the e-mail address or ID number you typed, the day you signed in, the day the list last said yes, and your name as the club's list has it, if the club lets the list tell it | The same file |
| A note of the last fault that stopped Kislap or the circuit it was running, if there ever was one: the version of Kislap, the line of its program the fault was at, the sentence the program says of such a fault (it may hold a number, or the name of a file), and the name of your graphics card. No circuit is in it | `%APPDATA%\Kislap\last-fault.txt` |
| A copy of the circuit that is open, while it has changes you have not saved. It is written a few times a minute, and taken away when you save, when you open another circuit and when you close Kislap. If Kislap or the computer goes down without warning, the copy is still there, and the next start opens it and takes it away | `%APPDATA%\Kislap\kept-NUMBER.kislap`, where NUMBER is the number Windows gave that Kislap |
| A mark that Kislap is starting: the time, and nothing else. It is there for the second or so until the window is shown. One that is found at the next start tells Kislap that a start did not get as far as its window | `%APPDATA%\Kislap\starting-NUMBER.txt` |
| A note that the graphics card is set aside, if a start ever ended so: when that was, and how to have the card tried again. While it is there Kislap draws without the card | `%APPDATA%\Kislap\no-card.txt` |

Nobody else is sent any of it. Deleting the settings puts Kislap back as it was when it was
new. "Sign out" on the page of the club takes the pass out of them. The note of a fault can
be deleted at any time; if you want the fault mended, you can put it in an issue yourself
(see "Questions" below), and Kislap never sends it. The copy of a circuit, the mark and the
note about the graphics card can be deleted at any time too: deleting the last, or choosing
"Try the graphics card again" in the File menu, has the card tried at the next start. (A
Kislap from the Microsoft Store keeps all of these in its own corner of your computer, under
`%LOCALAPPDATA%\Packages\JanClydeJC.Kislap_bazsqty0rqz9g`, which Windows removes when Kislap
is uninstalled.)

## Signing in to the Arcade Club

Some of Kislap is for the members of the Arcade Club of JIECEP - CSU. A member signs in once
with the e-mail address or the ID number that is on the club's list.

When you press "Sign in", and only then, Kislap does two things over an encrypted connection:

1. It reads a small public file on GitHub (`club.json` in the project of Kislap) that says
   where the club keeps its list. Nothing of yours is sent with that, except what every
   request on the internet carries: your address on the network.
2. It asks the club's list, a script that reads a Google Sheet the club keeps, whether what
   you typed is on it. **What you typed is sent, and nothing else.** The answer is yes or
   no. With a yes the list also gives the name that stands in your own row, so that Kislap
   can say "Signed in as Juan dela Cruz" and greet you by it. It is shown on the home page
   and on the page of the club, on your computer, and sent nowhere. The club can switch
   that off, and Kislap then shows what you typed with most of it left out. Anybody who
   knows an address or a number that is on the list can learn the name that goes with it
   in this way, and nothing else about its owner.

When the pass on your computer is a month old, Kislap asks the list once more when it starts,
with the same address or number, to see that you are still a member.

The list itself belongs to the club. What the club keeps about its members, and for how long,
is the club's to say: ask its officers. The script runs on Google's servers, and Google
handles those requests under its own privacy policy.

There is no password. Do not type a password into that page.

## ESP32 boards and the network

Kislap can run the sketch of an ESP32 board, and such a sketch can use Wi-Fi. That Wi-Fi is
inside Kislap: the boards of a circuit reach each other, and what Kislap answers itself. Three
things let more through, and each of them is yours to do:

- **"Open its page"**, and the door in the window of the broker, open a server of a board to
  your own computer and to no other: your browser can then show the page the board serves, for
  as long as the circuit runs.
- **"Sketches may reach the internet"**, off until you switch it on: a sketch may then reach
  real servers (a time server, a broker, a web service).
- **"and this computer and its own network"**, off until you switch it on: a sketch may then
  reach programs on your computer and machines on your network.

With a switch on, the sketch you are running decides what is sent and where. A circuit somebody
gave you carries a sketch too: read it before you let it out.

## Links that open your browser

"Look for a newer version", the creator's Facebook profile in the About window, and "How to
join" on the page of the club open a page in your browser. From there on, that site's own
policy applies. "Look for a newer version" tells the page which version you have, and nothing
else.

## Children

Kislap is made for students. It asks for no personal information beyond what a member types
to sign in.

## Changes

If Kislap ever sends anything more than this page says, this page will say so first, and the
version at its head will change.

## Questions

Kislap was made by Jan Clyde Talosig for the students of JIECEP - CSU. Write an issue at
<https://github.com/JanClyde05/Kislap/issues>, or use "Say hello" in the About window of
Kislap.
