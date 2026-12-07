/**
 * The list of the Arcade Club, answering Kislap.
 *
 * Kislap asks one question when a member signs in: is this e-mail address, or this ID
 * number, on the list? This script belongs to the sheet the list is kept in, and it
 * answers yes or no:
 *
 *     https://script.google.com/macros/s/.../exec?id=someone@example.com
 *     {"kislap":1,"member":true}
 *
 * Nothing else leaves the sheet: no name, no row, no other column. The sheet itself stays
 * private. The list is read every time it is asked, so somebody who was added a minute ago
 * can sign in, and somebody who was taken off is out the next time Kislap asks.
 *
 * How to put it on the sheet is in tools/club/README.md.
 */

/** The tab the members are on, by its name. Left empty, it is the first tab. */
const SHEET_NAME = '';

/** The row that holds the headings of the columns, counted from 1. */
const HEADING_ROW = 1;

/**
 * Kislap asks here.
 */
function doGet(request) {
  const asked = tidy(request && request.parameter ? request.parameter.id : '');
  let member = false;
  if (asked.length >= 5 && asked.length <= 120) {
    member = everyone().has(key(asked));
  }
  return ContentService
      .createTextOutput(JSON.stringify({kislap: 1, member: member}))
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

/** The tab the members are on. */
function membersSheet() {
  const book = SpreadsheetApp.getActiveSpreadsheet();
  return SHEET_NAME ? book.getSheetByName(SHEET_NAME) : book.getSheets()[0];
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

/** Everything a member can sign in with, from every row of the list. */
function everyone() {
  const sheet = membersSheet();
  const known = new Set();
  if (!sheet) {
    return known;
  }
  const rows = sheet.getDataRange().getDisplayValues();
  const where = columns(rows);
  for (let row = HEADING_ROW; row < rows.length; row++) {
    for (const column of where) {
      const value = key(tidy(rows[row][column.at]));
      if (value.length >= 5) {
        known.add(value);
      }
    }
  }
  return known;
}

/**
 * Run this once from the editor (choose "checkSetup" above, press Run) to see what the
 * script makes of the sheet: the columns it looks in, and how many entries it found. It
 * shows no entry itself.
 */
function checkSetup() {
  const sheet = membersSheet();
  if (!sheet) {
    console.log('There is no tab called "' + SHEET_NAME + '". Set SHEET_NAME to the name of the tab the members are on.');
    return;
  }
  const rows = sheet.getDataRange().getDisplayValues();
  const where = columns(rows);
  if (where.length === 0) {
    console.log('No column of the tab "' + sheet.getName() + '" has a heading for an e-mail address or an ID number in row ' + HEADING_ROW + '.');
    console.log('The headings there are: ' + (rows[HEADING_ROW - 1] || []).join(' | '));
    console.log('Name a column "Email" or "ID number", or set HEADING_ROW to the row the headings are in.');
    return;
  }
  console.log('Tab: ' + sheet.getName());
  console.log('A member signs in with: ' + where.map(function(column) { return column.heading; }).join(', '));
  console.log('Entries found: ' + everyone().size);
}
