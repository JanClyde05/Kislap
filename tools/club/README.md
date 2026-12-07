# The list of the Arcade Club

Kislap is one program, and everybody may have it. What the first Kislap had is open to all.
What was made after it (the ESP32 family with its Wi-Fi, the parts that are several devices,
and what comes next) opens for a member of the Arcade Club of JIECEP - CSU who signs in once.

Signing in is one question: is this e-mail address, or this ID number, on the club's list?
The list is the Google Sheet the club already keeps. Kislap never reads the sheet, and the
sheet stays private. A small script that belongs to the sheet is asked, and it answers yes or
no and nothing else.

```text
Kislap  ->  club.json on GitHub      where is the list?
Kislap  ->  the script on the sheet  ?id=someone@example.com
        <-                           {"kislap":1,"member":true}
```

There are three files:

- `tools/club/Code.gs`: the script that goes on the sheet.
- `club.json`, at the head of the project: the address of that script, and of the page where
  one joins. Kislap reads it from GitHub each time somebody signs in, so the club can move its
  list without a new Kislap.
- `tools/club/check.js`: tries `Code.gs` on this computer, without Google
  (`node tools/club/check.js`).

## Putting the script on the sheet (once, about five minutes)

Do this signed in to the Google account that owns the sheet.

1. Open the sheet. In the menu: **Extensions**, then **Apps Script**. An editor opens in a new
   tab, with a file called `Code.gs` that holds an empty function.
2. Delete what is in that file, and paste all of `tools/club/Code.gs` in its place. Press the
   save button. Give the project a name when it asks, for example `Kislap club list`.
3. Above the code there is a list of functions. Choose **checkSetup**, and press **Run**.
   The first time, Google asks for permission: the script wants to read this spreadsheet. Choose
   your account, then **Advanced**, then **Go to Kislap club list**, then **Allow**. (Google
   says the app is not verified, because you wrote it yourself a minute ago. That is as it
   should be.)
4. Read what it wrote under **Execution log**. It names the columns a member can sign in
   with and counts the entries, like this:

   ```text
   Tab: Form responses 1
   A member signs in with: Email Address, Student ID No.
   Entries found: 57
   ```

   If it says that no column has such a heading, see "The columns" below.
5. Press **Deploy**, then **New deployment**. Press the cog beside "Select type" and choose
   **Web app**. Fill it in like this:
   - Description: `Kislap`
   - Execute as: **Me**
   - Who has access: **Anyone**

   Press **Deploy**. Copy the **Web app URL**: it ends in `/exec`.
6. Try it in a browser. Put `?id=` and an address that is on the list after the URL:

   ```text
   https://script.google.com/macros/s/AKfy...../exec?id=someone@example.com
   ```

   The page must say `{"kislap":1,"member":true}`, and `false` for an address that is not on
   the list. If a sign-in page of Google comes instead, "Who has access" was not set to
   **Anyone**.
7. Open `club.json` in the project on GitHub (the pencil edits it), put the URL between the
   quotes of `"list"`, and commit:

   ```json
   {
     "list": "https://script.google.com/macros/s/AKfy...../exec",
     "join": "https://the page or the form where one joins, if there is one"
   }
   ```

   A few minutes later every Kislap can sign members in. Until then the page in Kislap says
   that the club has not opened its list yet.

"Execute as me" means the script reads the sheet as you do, and "Anyone" means Kislap may ask
it without being signed in to Google. Neither opens the sheet to anybody: the only thing that
can be got out of it is yes or no.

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
- **A change to the script:** paste the new `Code.gs`, save, then **Deploy**, **Manage
  deployments**, the pencil, **Version: New version**, **Deploy**. The URL stays the same.
  (A *new deployment* would get a new URL, which would have to be put in `club.json`.)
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
that the list answered in a way it does not understand. Deploy the script from a personal
Google account that can edit the sheet, or keep the list in a sheet that such an account owns.
