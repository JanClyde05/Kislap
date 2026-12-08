// Tries Code.gs without Google: the sheet and the answer are stood in for, and the script
// is asked what Kislap asks it.
//
//     node tools/club/check.js
//
// It ends with 0 when every answer is the right one. Run it after a change to Code.gs,
// before the script that answers for the list is replaced.
const fs = require('fs');
const path = require('path');
const vm = require('vm');

// A sheet as a form leaves it: a time, an address, a name, an ID number, a telephone.
const SHEET = [
  ['Timestamp', 'Email Address', 'Full name', 'Student ID No.', 'Contact number', 'Paid'],
  ['12/1/2026 9:00', 'Juan.DelaCruz@Gmail.com ', 'Juan dela Cruz', '21-00123', '09171234567', 'yes'],
  ['12/2/2026 9:30', 'maria@example.org', 'Maria Clara', '2022 00456', '09181234567', 'yes'],
  ['12/3/2026 8:15', '', 'No Address', '23-00789', '', 'no'],
];

// Google, stood in for. `belongs` is whether the script is the sheet's own; `id` is the
// ID under which the sheet can be opened by a script that is not; `tabs` are the names
// of its tabs, the first of which holds the rows.
function standIns(rows, {belongs = true, id = 'the-id-of-the-sheet', tabs = ['Form responses 1']} = {}) {
  const sheet = {
    getName: () => tabs[0],
    getDataRange: () => ({getDisplayValues: () => rows}),
  };
  const book = {
    getSheets: () => [sheet],
    getSheetByName: (name) => (tabs.includes(name) ? sheet : null),
  };
  return {
    console,
    Set,
    JSON,
    String,
    Error,
    SpreadsheetApp: {
      getActiveSpreadsheet: () => (belongs ? book : null),
      openById: (asked) => {
        if (asked !== id) {
          throw new Error('Requested entity was not found.');
        }
        return book;
      },
    },
    ContentService: {
      MimeType: {JSON: 'application/json'},
      createTextOutput: (text) => ({text, setMimeType(kind) { this.kind = kind; return this; }}),
    },
  };
}

const code = fs.readFileSync(path.join(__dirname, 'Code.gs'), 'utf8');

// The script as somebody set it up: with these words between the quotes of its settings.
function script(settings, google) {
  let text = code;
  for (const [name, value] of Object.entries(settings)) {
    const empty = `const ${name} = '';`;
    if (!text.includes(empty)) {
      throw new Error(`Code.gs has no empty setting ${name}`);
    }
    text = text.replace(empty, `const ${name} = '${value}';`);
  }
  const world = vm.createContext(google);
  vm.runInContext(text, world);
  return world;
}

function ask(world, id) {
  const answer = world.doGet(id === undefined ? {} : {parameter: {id}});
  if (answer.kind !== 'application/json') {
    throw new Error('the answer is not said to be JSON');
  }
  return answer.text;
}

// What checkSetup writes into the log.
function setup(world) {
  const said = [];
  world.console = {log: (line) => said.push(line)};
  world.checkSetup();
  return said.join('\n');
}

const YES = '{"kislap":1,"member":true}';
const NO = '{"kislap":1,"member":false}';
const cases = [
  // An address, however its capitals are typed, and with the space a form leaves.
  ['juan.delacruz@gmail.com', YES],
  ['  Juan.DelaCruz@GMAIL.com', YES],
  ['maria@example.org', YES],
  // An ID number, with its dash, without it, and with a space.
  ['21-00123', YES],
  ['2100123', YES],
  ['21 00123', YES],
  ['2022-00456', YES],
  ['23-00789', YES],
  // Not on the list.
  ['pedro@example.org', NO],
  ['21-00124', NO],
  // A name, a telephone number and what is in other columns open nothing.
  ['juan dela cruz', NO],
  ['Maria Clara', NO],
  ['09171234567', NO],
  ['yes', NO],
  // Nothing, and too little.
  ['', NO],
  ['2100', NO],
  [undefined, NO],
];

let wrong = 0;
let asked = 0;
function hold(what, well, said) {
  asked += 1;
  if (!well) {
    wrong += 1;
    console.log(`WRONG ${what}: ${said}`);
  }
}

// The script of the sheet itself, as it comes: nothing set.
const own = script({}, standIns(SHEET));
for (const [id, expected] of cases) {
  const got = ask(own, id);
  hold(JSON.stringify(id), got === expected, `${got}, and not ${expected}`);
}
let said = setup(own);
hold('checkSetup', said.includes('Email Address, Student ID No.') && said.includes('Entries found: 5'), said);

// A list that cannot be read is said to be one. Nobody is told that they are not on it:
// the answer has no "member", and Kislap says that it does not understand the list.
function unread(what, world, words) {
  const got = ask(world, 'juan.delacruz@gmail.com');
  const answer = JSON.parse(got);
  const said = setup(world);
  const well = answer.kislap === 1 && !('member' in answer) && String(answer.error).includes(words) && said.includes(words);
  hold(what, well, `${got} / ${said}`);
}
unread('a sheet without a column to sign in with', script({}, standIns([['Name', 'Section'], ['Juan', 'A']])), 'No column');
unread('a tab that is not there', script({SHEET_NAME: 'Members'}, standIns(SHEET)), 'There is no tab called "Members"');

// The same script in a project of its own, beside a sheet that has a script already:
// it opens the sheet by the ID it was given.
const apart = script({SHEET_ID: 'the-id-of-the-sheet'}, standIns(SHEET, {belongs: false}));
hold('a project of its own, a member', ask(apart, '21-00123') === YES, ask(apart, '21-00123'));
hold('a project of its own, a stranger', ask(apart, 'pedro@example.org') === NO, ask(apart, 'pedro@example.org'));
said = setup(apart);
hold('checkSetup in a project of its own', said.includes('Entries found: 5'), said);
unread('a project of its own that was not given the ID', script({}, standIns(SHEET, {belongs: false})), 'SHEET_ID is empty');
unread('an ID that opens nothing', script({SHEET_ID: 'another-id'}, standIns(SHEET, {belongs: false})), 'could not be opened');

// Too little is not looked up at all, and so is answered even where the list cannot be read.
hold('too little, where the list cannot be read', ask(script({}, standIns(SHEET, {belongs: false})), '21') === NO, 'it was looked up');

console.log(wrong === 0 ? `Code.gs answers as it should: ${asked} questions.` : `${wrong} answer(s) are wrong.`);
process.exit(wrong === 0 ? 0 : 1);
