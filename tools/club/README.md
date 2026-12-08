# The list of the Arcade Club

Kislap is one program, and everybody may have it. What the first Kislap had is open to all.
What was made after it (the ESP32 family with its Wi-Fi, the parts that are several devices,
and what comes next) opens for a member of the Arcade Club of JIECEP - CSU who signs in once.

Signing in is one question: is this e-mail address, or this ID number, on the club's list?
The list is the Google Sheet the club already keeps. Kislap never reads the sheet, and the
sheet stays private. A small script that is allowed to read the sheet is asked, and it answers
yes or no, and for a member the name in their own row, so that Kislap can greet them by it.

```text
Kislap  ->  club.json on GitHub      where is the list?
Kislap  ->  the script               ?id=someone@example.com
        <-                           {"kislap":1,"member":true,"name":"Juan dela Cruz"}
```

There are three files:

- `tools/club/Code.gs`: the script. It only reads the list; it changes nothing in the sheet.
- `club.json`, at the head of the project: the address of that script, and of the page where
  one joins. Kislap reads it from GitHub each time somebody signs in, so the club can move its
  list without a new Kislap.
- `tools/club/check.js`: tries `Code.gs` on this computer, without Google
  (`node tools/club/check.js`).

## First: does the sheet already have a script?

Open the sheet. In the menu: **Extensions**, then **Apps Script**. An editor opens in a new
tab. Look at what is in it, and change nothing yet.

- **It holds anything other than an empty `function myFunction() { }`:** the sheet has a
  script of its own already, which somebody wrote for the club: one that keeps a form and
  the sheet in step, for example. **Do not paste over it, do not save, do not run anything.
  Close that tab.** Kislap's script goes in a project of its own: way A below. The club's
  script is never opened again.
- **It holds only the empty function:** the sheet has no script. Way A works here too; way B
  is a little shorter.

If Kislap's script was already pasted over a script that was there, see "If it was pasted
over another script" at the end of this page, before anything else.

## Way A: a project of its own (about five minutes)

Do this signed in to a Google account that can open the sheet. The account that owns the
sheet is the simple choice; an account the sheet is shared with will do as well.

1. Find the ID of the sheet. It is the long word in the address of the sheet, between `/d/`
   and `/edit`:

   ```text
   https://docs.google.com/spreadsheets/d/THIS-LONG-WORD-IS-THE-ID/edit
   ```

2. Go to <https://script.google.com> and press **New project**. An editor opens with a file
   called `Code.gs` that holds an empty function. Press on "Untitled project" at the top and
   name it `Kislap club list`.
3. Delete the empty function, and paste all of `tools/club/Code.gs` in its place.
4. Near the top of what you pasted is the line `const SHEET_ID = '';`. Put the ID of the
   sheet between the two quotes:

   ```js
   const SHEET_ID = 'THIS-LONG-WORD-IS-THE-ID';
   ```

   Press the save button (the disk above the code, or Ctrl+S).
5. Above the code there is a list of functions. Choose **checkSetup**, and press **Run**.
   The first time, Google asks for permission ("What Google asks leave for", below, says
   what it asks and why). Choose your account, then **Advanced**, then **Go to Kislap club
   list (unsafe)**, then **Allow**. Google says the app is not verified because you made it
   yourself a minute ago. That is as it should be.
6. Read what it wrote under **Execution log**. It names the columns a member can sign in
   with, counts the entries, and names the column it reads a member's name from, like this:

   ```text
   Tab: Form responses 1
   A member signs in with: Email Address, Student ID No.
   Entries found: 57
   A member is told their name, from: Full name
   ```

   If it says something else, it says what to change: the ID, the name of the tab, the
   headings ("The columns", below), or which column holds the names ("The name of a
   member", below).
7. Press **Deploy**, then **New deployment**. Press the cog beside "Select type" and choose
   **Web app**. Fill it in like this:
   - Description: `Kislap`
   - Execute as: **Me**
   - Who has access: **Anyone**

   Press **Deploy**. Copy the **Web app URL**: it ends in `/exec`.

Then go on with "Trying it" below.

## Way B: as the script of the sheet (only when the sheet has none)

1. Open the sheet. **Extensions**, then **Apps Script**. The file `Code.gs` holds an empty
   `function myFunction() { }` and nothing else. If it holds anything else, stop: this is
   not your way (see the head of this page).
2. Delete the empty function, and paste all of `tools/club/Code.gs` in its place. Leave
   `SHEET_ID` empty. Press the save button, and name the project `Kislap club list`.
3. Go on with steps 5, 6 and 7 of way A.

## Trying it

In a private window of the browser (one that is not signed in to Google), put `?id=` and an
address that is on the list after the URL:

```text
https://script.google.com/macros/s/AKfy...../exec?id=someone@example.com
```

- `{"kislap":1,"member":true,"name":"Juan dela Cruz"}`: it works (without `"name"` where
  the script found no column of names, or was told to keep them). Try an address that is
  not on the list too: it must say `{"kislap":1,"member":false}`, with no name.
- `{"kislap":1,"error":"..."}`: the script could not read the list, and the words after
  `error` say why. Kislap tells a member that it does not understand the list: nobody is
  told that they are not on it.
- A sign-in page of Google: "Who has access" was not set to **Anyone**, or the account is a
  school's (the last section of this page).

## Telling Kislap where it is: club.json

`club.json` is a small file at the head of the project on GitHub. It has two addresses:

```json
{
  "about": "...",
  "list": "https://script.google.com/macros/s/AKfy...../exec",
  "join": ""
}
```

- `"list"`: the Web app URL, all of it, ending in `/exec`, without `?id=`.
- `"join"`: the address of a page where somebody learns how to join the club (a form, a
  page on Facebook). When it is there, the page in Kislap shows a button "How to join" that
  opens it. Left empty, the page says "To join the club, ask one of its officers."
- `"about"` is for whoever reads the file. Leave it.

To change it on GitHub: open <https://github.com/JanClyde05/Kislap/blob/main/club.json>,
press the pencil ("Edit this file"), put the URL between the quotes after `"list"`, press
**Commit changes**, and again **Commit changes** in the window that comes. Keep the quotes
and the commas where they are.

GitHub hands the new file out within about five minutes. No new Kislap is needed: from then
on, in every Kislap from 0.1.5, **File**, then **Arcade Club: sign in...**, takes an address
or an ID number that is on the list. Until then the page says that the club has not opened
its list yet.

"Execute as me" means the script reads the sheet as you do, and "Anyone" means Kislap may ask
it without being signed in to Google. Neither opens the sheet to anybody: the only thing that
can be got out of it is yes or no, and with a yes the name of that one row (the next part
says how to keep that in too).

## The name of a member

A member who signs in is told the name that stands in their own row, and Kislap says
"Signed in as Juan dela Cruz" and greets them on its home page. The script finds the name
by the headings of row 1:

| A heading | Is taken as |
|---|---|
| `Name`, `Full name`, `Complete name`, `Name (Last name, First name, M.I.)` | the whole name |
| `First name`, `Given name` together with `Last name`, `Surname`, `Family name` | put together, first name first |

A name written family name first, "DELA CRUZ, Juan P.", is turned round as it is said:
"Juan P. Dela Cruz". A name, or the part of it before or after the comma, that was typed
all in capitals or all in small letters is written as a name is: "JUAN DELA CRUZ" is
greeted as "Juan Dela Cruz" (two capitals that are not known as a name, as "JC", are left
as initials, and "III" stays as it is). What was typed with both kinds of letter is left
exactly as it was typed.

Kisla greets by the given names where the sheet shows which they are: after the comma, in
a column of their own, or before the letter of a middle name ("Jan Clyde B. Talosig" is
greeted as Jan Clyde). Otherwise she greets by the first word of the name.

What stands in brackets or after a colon is taken as an explanation of the heading: `Full
name (as on your school ID)` is the whole name. A nickname, a user name, a middle name,
"Jr." in a column of its own, a name in a game or of an account (`In-game name`, `GCash
name`, `Facebook name`), and the name of a school, a parent or a team are not taken.

`checkSetup` says which column it reads the name from. If that is not the right one, or it
found none, write the heading of the right column between the quotes of `NAME_COLUMN` at
the top of the script, as it stands in the sheet, and run `checkSetup` again. The sheet and
the form are left as they are.

It is told only to somebody who typed an address or a number that is on the list. That
means: **whoever knows the address or the ID number of a member can learn that member's
name**, by typing it into Kislap or into the address of the script. If the club would
rather not, set `TELL_NAME` to `false` at the top of the script: then nothing but yes or
no leaves the sheet, and Kislap shows what was typed with most of it left out
(`ju•••@gmail.com`).

## What Google asks leave for

When the script is run for the first time Google asks: "See, edit, create, and delete all
your Google Sheets spreadsheets". Google has one permission for opening a spreadsheet from a
script, and that is how it words it. The script does much less: it opens the one sheet,
reads the columns named below, and writes nothing.

To have Google hold it to that, before step 5: press the cog at the left (**Project
Settings**), tick **Show "appsscript.json" manifest file in editor**, go back to the editor
(the `< >` at the left) and open `appsscript.json`. Add one line, the one with
`oauthScopes`, and a comma at the end of the line before it. Leave the other lines as they
are. It then reads something like this:

```json
{
  "timeZone": "Asia/Manila",
  "dependencies": {},
  "exceptionLogging": "STACKDRIVER",
  "runtimeVersion": "V8",
  "oauthScopes": ["https://www.googleapis.com/auth/spreadsheets.readonly"]
}
```

Save. Google then asks for "See all your Google Sheets spreadsheets", and the script cannot
change a sheet even by mistake. This is for way A, and the script works without it.

## The columns

The script looks in every column whose heading (in row 1) names an e-mail address or an ID
number:

| A heading with the word | For example |
|---|---|
| `email`, `e-mail`, `gmail` or `mail` | Email Address, Gmail, E-mail |
| `id` | ID number, Student ID, ID No. |
| `student` together with `number` or `no` | Student number, Student No. |

Names, telephone numbers and everything else are not looked in. Capital letters do not
matter, nor do spaces around what is typed. An ID number is compared by its letters and
figures alone: `21-00123`, `21 00123` and `2100123` are the same member.

If the members are not on the first tab of the sheet, write the name of their tab in
`SHEET_NAME` at the top of the script. If the headings are not in row 1, set `HEADING_ROW`.

## Changing things later

- **A new member, or one who left:** change the sheet. Nothing else. The list is read every
  time it is asked.
- **A change to the script:** paste the new `Code.gs` into Kislap's own project (put the ID
  back into `SHEET_ID`), save, then **Deploy**, **Manage deployments**, the pencil,
  **Version: New version**, **Deploy**. The URL stays the same. (A *new deployment* would get
  a new URL, which would have to be put in `club.json`.)
- **Closing the door:** **Deploy**, **Manage deployments**, **Archive**. Nobody new can sign
  in. Members who are signed in stay so until their pass is looked at again.

## What a member's computer keeps, and for how long

A pass in the settings of Kislap (`%APPDATA%\Kislap\settings.json`): what was typed, the day
of signing in, and the day the list last said yes. Kislap asks the list again when the pass is
a month old. Without the internet the pass holds for ninety days, so that a laptop in a room
without Wi-Fi still opens. "Sign out" on the page of the club throws the pass away.

## What this is, and what it is not

It is a list of names at a door, not a lock.

- There is no password. Whoever knows an address or a number that is on the list can sign in
  with it.
- Somebody who has the address of the script can ask it whether an address is on the list,
  one address at a time. It never says who the members are.
- Kislap is open source. Somebody who can build programs can build a Kislap with nothing
  closed. The club's part is for those who would rather join the club than do that.

If the club ever needs a real lock (payments, or something worth stealing), it needs accounts
with passwords and a server of its own. That is a different piece of work from this one.

## If the sheet belongs to a school account

A Google Workspace of a school may forbid a web app that "Anyone" can reach, and offer only
"Anyone within" the school. Kislap then gets a sign-in page instead of an answer, and says
that the list answered in a way it does not understand. Take way A from a personal Google
account: share the sheet with that account (as a viewer is enough), and make the project
there. The sheet stays where it is.

## If it was pasted over another script

The first version of this page said "delete what is in that file", and took the file to be
empty. On a sheet that already has a script, that deletes the club's script.

1. **Do not press Run, and do not close the tab.** The name of a function of the old script
   may still stand beside the Run button: it is not Kislap's, and running it does nothing
   good now.
2. Click into the code and press **Ctrl+Z** until the old script is back: every press takes
   back one change. When its first lines are there again, press the save button (Ctrl+S).
3. Look at **Triggers** (the alarm clock at the left). What is listed there runs by itself,
   on a timer or when a form is sent in, and needs the old script as it was.
4. If the tab was closed after saving, the old script is gone from the editor. Whoever
   wrote it may have a copy; **Project History**, at the left, has it if a version of it
   was ever kept by deploying it. Until it is back, what it did for the sheet is not done.
5. Then take way A. The club's script is left alone from here on.
