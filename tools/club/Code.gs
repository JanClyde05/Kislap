/**
 * The list of the Arcade Club, answering Kislap.
 *
 * Kislap asks one question when a member signs in: is this e-mail address, or this ID
 * number, on the list? This script answers yes or no:
 *
 *     https://script.google.com/macros/s/.../exec?id=someone@example.com
 *     {"kislap":1,"member":true}
 *
 * A member is also told the name that stands in their own row, so that Kislap can greet
 * them by it (TELL_NAME, below, switches that off):
 *
 *     {"kislap":1,"member":true,"name":"Juan dela Cruz","first":"Juan"}
 *
 * Nothing else leaves the sheet: no row, no other column, and no name to somebody who did
 * not type an address or a number that is on the list. The sheet itself stays private.
 * The list is read every time it is asked, so somebody who was added a minute ago can
 * sign in, and somebody who was taken off is out the next time Kislap asks.
 *
 * It only reads. It can be put in one of two places, and tools/club/README.md says how:
 *
 * - in a project of its own at script.google.com, with the ID of the sheet in SHEET_ID.
 *   This is the way to take when the sheet already has a script: that script is not
 *   opened, and nothing in it is changed;
 * - or as the script of the sheet itself (Extensions, Apps Script), when the sheet has
 *   none yet. SHEET_ID is then left empty.
 *
 * Do not paste it over a script that is already there.
 */

/**
 * The ID of the sheet the list is kept in: the long word in its address, between /d/ and
 * /edit. Left empty, the list is the sheet this script belongs to.
 */
const SHEET_ID = '';

/** The tab the members are on, by its name. Left empty, it is the first tab. */
const SHEET_NAME = '';

/** The row that holds the headings of the columns, counted from 1. */
const HEADING_ROW = 1;

/**
 * Whether a member who signs in is told the name in their own row. Kislap then says
 * "Signed in as Juan dela Cruz" in place of "Signed in as ju•••@gmail.com". It is told
 * only to somebody who typed an address or a number that is on the list: whoever knows
 * one of those can learn the name that goes with it. Set it to false, and nothing but yes
 * or no leaves the sheet.
 */
const TELL_NAME = true;

/**
 * The heading of the column that holds the name of a member, as it stands in the row of
 * headings. Left empty, the script finds the column by itself, and checkSetup says which
 * one it found: write a heading here only if that was the wrong one.
 */
const NAME_COLUMN = '';

/**
 * Kislap asks here.
 */
function doGet(request) {
  const asked = tidy(request && request.parameter ? request.parameter.id : '');
  let answer = {kislap: 1, member: false};
  if (asked.length >= 5 && asked.length <= 120) {
    try {
      const found = list();
      const row = everyone(found).get(key(asked));
      answer.member = row !== undefined;
      if (answer.member && TELL_NAME) {
        const called = nameOf(found.rows[row], names(found.rows));
        if (called.name) {
          answer.name = called.name;
        }
        if (called.first) {
          answer.first = called.first;
        }
      }
    } catch (problem) {
      // The list could not be read. That is said, and nobody is told that they are not
      // on it: Kislap takes an answer without "member" for one it does not understand.
      answer = {kislap: 1, error: String(problem && problem.message ? problem.message : problem)};
    }
  }
  return ContentService
      .createTextOutput(JSON.stringify(answer))
      .setMimeType(ContentService.MimeType.JSON);
}

/** What somebody typed or what a cell holds, without the space around it, in small letters. */
function tidy(value) {
  return String(value === null || value === undefined ? '' : value).trim().toLowerCase();
}

/**
 * What two ways of writing the same thing have in common. An e-mail address is taken as
 * it is. A number is taken by its letters and figures alone, so that 21-00123, 21 00123
 * and 2100123 are the same member.
 */
function key(value) {
  if (value.indexOf('@') >= 0) {
    return value.replace(/\s+/g, '');
  }
  return value.replace(/[^a-z0-9]/g, '');
}

/**
 * Whether a column is one a member can sign in with, by its heading: an e-mail address
 * ("Email", "E-mail address", "Gmail"), or an ID number ("ID", "ID No.", "Student number").
 * A telephone number is not ("Contact number"), and neither is a name.
 */
function signsIn(heading) {
  const words = tidy(heading).replace(/e-mail/g, 'email').split(/[^a-z0-9]+/).filter(String);
  const has = function(word) { return words.indexOf(word) >= 0; };
  if (has('email') || has('gmail') || has('mail')) {
    return true;
  }
  if (has('id') || has('idno') || has('idnumber')) {
    return true;
  }
  return has('student') && (has('number') || has('no') || has('num'));
}

/**
 * The tab the members are on. What is in the way of reading it is said in words that
 * tell what to change: a script without a sheet, an ID that opens nothing, a tab that is
 * not there.
 */
function membersSheet() {
  let book = null;
  if (SHEET_ID) {
    try {
      book = SpreadsheetApp.openById(SHEET_ID);
    } catch (problem) {
      throw new Error('The sheet with the ID in SHEET_ID could not be opened. Is it the long word between /d/ and /edit of its address, and can this account open the sheet? Google says: ' + (problem && problem.message ? problem.message : problem));
    }
  } else {
    book = SpreadsheetApp.getActiveSpreadsheet();
  }
  if (!book) {
    throw new Error('This script does not belong to a sheet, and SHEET_ID is empty. Put the ID of the sheet between the quotes of SHEET_ID: the long word in its address, between /d/ and /edit.');
  }
  const sheet = SHEET_NAME ? book.getSheetByName(SHEET_NAME) : book.getSheets()[0];
  if (!sheet) {
    throw new Error('There is no tab called "' + SHEET_NAME + '". Set SHEET_NAME to the name of the tab the members are on.');
  }
  return sheet;
}

/** The headings of the columns a member can sign in with, and where those columns are. */
function columns(rows) {
  const headings = rows.length >= HEADING_ROW ? rows[HEADING_ROW - 1] : [];
  const found = [];
  for (let column = 0; column < headings.length; column++) {
    if (signsIn(headings[column])) {
      found.push({at: column, heading: String(headings[column])});
    }
  }
  return found;
}

/**
 * The list as it stands: the tab, its rows, and the columns a member can sign in with.
 * A tab without such a column is said to be one, with the headings it has.
 */
function list() {
  const sheet = membersSheet();
  const rows = sheet.getDataRange().getDisplayValues();
  const where = columns(rows);
  if (where.length === 0) {
    throw new Error('No column of the tab "' + sheet.getName() + '" has a heading for an e-mail address or an ID number in row ' + HEADING_ROW + '. The headings there are: ' + (rows[HEADING_ROW - 1] || []).join(' | ') + '. Name a column "Email" or "ID number", or set HEADING_ROW to the row the headings are in.');
  }
  return {sheet: sheet, rows: rows, where: where};
}

/**
 * Everything a member can sign in with, from every row of the list, each with the row it
 * stands in. Where two rows hold the same, the first of them is the member's.
 */
function everyone(found) {
  const known = new Map();
  for (let row = HEADING_ROW; row < found.rows.length; row++) {
    for (const column of found.where) {
      const value = key(tidy(found.rows[row][column.at]));
      if (value.length >= 5 && !known.has(value)) {
        known.set(value, row);
      }
    }
  }
  return known;
}

/**
 * Words that make a heading with "name" in it the name of something else: another way of
 * calling the member or a part that is not the name, somebody else, a place or a body, an
 * account, a game or a payment.
 */
const NOT_THE_MEMBER = [
  'nick', 'user', 'alias', 'preferred', 'pen', 'pet', 'code', 'maiden', 'extension', 'ext', 'suffix', 'prefix',
  'mother', 'father', 'guardian', 'parent', 'spouse', 'sibling', 'relative', 'kin', 'emergency', 'contact',
  'adviser', 'advisor', 'teacher', 'instructor', 'professor', 'coach', 'mentor', 'officer', 'recruiter',
  'referrer', 'referred', 'referral', 'invited', 'representative', 'witness', 'partner',
  'school', 'university', 'college', 'campus', 'department', 'course', 'program', 'programme', 'section',
  'company', 'business', 'organization', 'organisation', 'org', 'team', 'group', 'squad', 'guild', 'clan',
  'project', 'event', 'file',
  'account', 'acct', 'profile', 'display', 'screen', 'handle', 'tag', 'game', 'ingame', 'ign', 'gamer',
  'gamertag', 'discord', 'steam', 'facebook', 'fb', 'messenger', 'instagram', 'ig', 'tiktok', 'telegram',
  'twitter', 'github', 'gcash', 'maya', 'paymaya', 'bank', 'payment', 'sender', 'payer', 'payor', 'receipt',
  'reference', 'device', 'wifi',
];

/**
 * What a column holds of a name, by its heading: 'full' for the whole of it ("Name",
 * "Full name", "Name (Last name, First name, M.I.)"), 'first' and 'last' where the two
 * have columns of their own, and nothing for everything else. What stands in brackets or
 * after a colon explains a heading and is not what it asks for: "Full name (as on your
 * school ID)" asks for a name, not for a school. A nickname, a user name, a middle name,
 * what follows a name ("Jr."), a name in a game or of an account, and the name of a
 * school, a parent or a team are not the member's name.
 */
function holdsName(heading) {
  const whole = String(heading === null || heading === undefined ? '' : heading);
  const wordsOf = function(text) { return tidy(text).split(/[^a-z0-9]+/).filter(String); };
  const among = function(words, list) { return list.some(function(word) { return words.indexOf(word) >= 0; }); };
  const firsts = ['first', 'given', 'firstname', 'givenname'];
  const lasts = ['last', 'family', 'sur', 'surname', 'lastname'];
  const asked = wordsOf(whole.replace(/\([^)]*\)|\[[^\]]*\]/g, ' ').split(/[(\[:\n]/)[0]);
  if (!among(asked, ['name', 'firstname', 'givenname', 'surname', 'lastname', 'fullname'])) {
    return '';
  }
  if (among(asked, NOT_THE_MEMBER) || (among(asked, ['middle']) && !among(asked, firsts) && !among(asked, lasts))) {
    return '';
  }
  // Which part of a name it is may stand in the brackets: "Name (Last name, First name)".
  const all = wordsOf(whole);
  const first = among(all, firsts);
  const last = among(all, lasts);
  if ((first && last) || among(asked, ['full', 'complete', 'whole', 'fullname'])) {
    return 'full';
  }
  return first ? 'first' : last ? 'last' : 'full';
}

/** Where the name of a member stands: the column of the whole name, of the first, of the last. */
function names(rows) {
  const headings = rows.length >= HEADING_ROW ? rows[HEADING_ROW - 1] : [];
  const where = {full: -1, first: -1, last: -1, headings: []};
  if (NAME_COLUMN) {
    // The column the club has named, and no other.
    for (let column = 0; column < headings.length; column++) {
      if (tidy(headings[column]) === tidy(NAME_COLUMN)) {
        where.full = column;
        where.headings.push(String(headings[column]));
        break;
      }
    }
    return where;
  }
  for (let column = 0; column < headings.length; column++) {
    const holds = holdsName(headings[column]);
    if (holds && where[holds] < 0) {
      where[holds] = column;
      where.headings.push(String(headings[column]));
    }
  }
  return where;
}

/** What a cell holds, on one line, with single spaces, and no longer than a name is. */
function oneLine(value) {
  return String(value === null || value === undefined ? '' : value).replace(/\s+/g, ' ').trim().slice(0, 80);
}

/**
 * Words of two letters that are names or parts of names. Any other two letters in a name
 * that was typed in capitals are taken for initials, as in "JC".
 */
const SHORT_NAMES = ['de', 'la', 'le', 'da', 'di', 'du', 'el', 'al', 'st', 'ma', 'jo', 'ed', 'bo', 'cy', 'ty',
  'li', 'lu', 'wu', 'xu', 'yu', 'su', 'tu', 'hu', 'ku', 'fu', 'mo', 'ye', 'yi', 'ng', 'go', 'co', 'uy', 'sy', 'dy',
  'ko', 'ho', 'so', 'lo', 'te', 'au'];

/**
 * A name as it is written. One that was typed all in capitals, or all in small letters,
 * gets a capital at the head of each word: "DELA CRUZ" becomes "Dela Cruz". Initials stay
 * capitals ("JC", and the "P." of a middle name), and so does "III". A name with both
 * kinds of letter is left as it was typed: whoever wrote "dela Cruz" or "McArthur" meant
 * it.
 */
function asWritten(name) {
  if (name !== name.toUpperCase() && name !== name.toLowerCase()) {
    return name;
  }
  return name.toLowerCase().replace(/[\p{L}\p{M}]+/gu, function(word, at) {
    const junior = word === 'jr' || word === 'sr';
    const initials = word.length === 1 || (word.length === 2 && SHORT_NAMES.indexOf(word) < 0 && !(junior && at > 0));
    if (initials || ['iii', 'vii', 'viii'].indexOf(word) >= 0) {
      return word.toUpperCase();
    }
    return word.charAt(0).toUpperCase() + word.slice(1);
  });
}

/** What may follow a name, after a comma: "Jr.", "Sr.", "III". */
const AFTER_A_NAME = /^(jr|sr|ii|iii|iv|v)\.?$/i;

/** The given names of "Juan Miguel P." or "Juan Jr. P.", without the letter of the middle name and the "Jr.". */
function givenOf(given) {
  const letter = /\s+[A-Za-z]\.?$/;
  return given.replace(letter, '').replace(/\s+(jr|sr|ii|iii|iv)\.?$/i, '').replace(letter, '');
}

/**
 * The name in a row, and the given names of it where they can be told: from the column of
 * the whole name, or from the first and the last put together. "DELA CRUZ, Juan P." is
 * turned round, as a name is said, and "Dela Cruz, Juan, Jr." keeps its "Jr." at the end.
 * The given names are what stands after the comma, or in a column of their own, or before
 * the letter of a middle name ("Jan Clyde B. Talosig"); where none of these is there,
 * Kislap greets by the first word of the name.
 */
function nameOf(row, where) {
  const cell = function(column) { return column >= 0 ? oneLine(row[column]) : ''; };
  const parts = cell(where.full).split(',').map(function(part) { return part.trim(); }).filter(String);
  let after = '';
  if (parts.length > 1 && AFTER_A_NAME.test(parts[parts.length - 1])) {
    const said = parts.pop();
    after = /^[js]r/i.test(said) ? said.charAt(0).toUpperCase() + said.slice(1).toLowerCase() : said.toUpperCase();
  }
  let first = asWritten(cell(where.first));
  let name = '';
  if (parts.length === 2) {
    name = asWritten(parts[1]) + ' ' + asWritten(parts[0]);
    first = first || asWritten(givenOf(parts[1]));
  } else {
    name = asWritten(parts.join(', '));
    // "Jan Clyde B. Talosig": what stands before the letter of the middle name are the
    // given names. Without such a letter they cannot be told from the family name.
    const middle = parts.length === 1 ? name.search(/\s[A-Za-z]\.?\s/) : -1;
    if (!first && middle > 0) {
      first = name.slice(0, middle).trim();
    }
  }
  if (!name) {
    name = (first + ' ' + asWritten(cell(where.last))).trim();
  }
  if (name && after) {
    name += ' ' + after;
  }
  return {name: name, first: name ? first : ''};
}

/**
 * Run this once from the editor (choose "checkSetup" above, press Run) to see what the
 * script makes of the sheet: the columns it looks in, and how many entries it found. It
 * shows no entry itself, and it changes nothing.
 */
function checkSetup() {
  let found;
  try {
    found = list();
  } catch (problem) {
    console.log(String(problem && problem.message ? problem.message : problem));
    return;
  }
  console.log('Tab: ' + found.sheet.getName());
  console.log('A member signs in with: ' + found.where.map(function(column) { return column.heading; }).join(', '));
  console.log('Entries found: ' + everyone(found).size);
  const called = names(found.rows);
  if (!TELL_NAME) {
    console.log('A member is not told their name: TELL_NAME is false.');
  } else if (called.headings.length === 0 && NAME_COLUMN) {
    console.log('A member is not told their name: no column has the heading that stands in NAME_COLUMN, "' + NAME_COLUMN + '". Write it as it is in the sheet.');
  } else if (called.headings.length === 0) {
    console.log('A member is not told their name: no column has a heading for one ("Name", "Full name", "First name" and "Last name"). Write the heading of the column with the names into NAME_COLUMN.');
  } else {
    console.log('A member is told their name, from: ' + called.headings.join(', '));
  }
}
