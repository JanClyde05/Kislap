// Tries Code.gs without Google: the sheet and the answer are stood in for, and the script
// is asked what Kislap asks it.
//
//     node tools/club/check.js
//
// It ends with 0 when every answer is the right one. Run it after a change to Code.gs,
// before the script on the sheet is replaced.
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

function standIns(rows) {
  const sheet = {
    getName: () => 'Form responses 1',
    getDataRange: () => ({getDisplayValues: () => rows}),
  };
  return {
    console,
    Set,
    JSON,
    String,
    SpreadsheetApp: {
      getActiveSpreadsheet: () => ({getSheets: () => [sheet], getSheetByName: () => sheet}),
    },
    ContentService: {
      MimeType: {JSON: 'application/json'},
      createTextOutput: (text) => ({text, setMimeType(kind) { this.kind = kind; return this; }}),
    },
  };
}

const code = fs.readFileSync(path.join(__dirname, 'Code.gs'), 'utf8');
const world = vm.createContext(standIns(SHEET));
vm.runInContext(code, world);

function ask(id) {
  const answer = world.doGet(id === undefined ? {} : {parameter: {id}});
  if (answer.kind !== 'application/json') {
    throw new Error('the answer is not said to be JSON');
  }
  return answer.text;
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
for (const [id, expected] of cases) {
  const got = ask(id);
  if (got !== expected) {
    wrong += 1;
    console.log(`WRONG ${JSON.stringify(id)}: ${got}, and not ${expected}`);
  }
}

// What checkSetup says of this sheet, and of one whose headings it cannot read.
const said = [];
world.console = {log: (line) => said.push(line)};
world.checkSetup();
if (!said.join('\n').includes('Email Address, Student ID No.') || !said.join('\n').includes('Entries found: 5')) {
  wrong += 1;
  console.log('WRONG checkSetup: ' + said.join(' / '));
}
const other = vm.createContext(standIns([['Name', 'Section'], ['Juan', 'A']]));
vm.runInContext(code, other);
const lost = [];
other.console = {log: (line) => lost.push(line)};
other.checkSetup();
if (!lost.join('\n').includes('No column') || other.doGet({parameter: {id: 'juan@example.org'}}).text !== NO) {
  wrong += 1;
  console.log('WRONG a sheet without such a column: ' + lost.join(' / '));
}

console.log(wrong === 0 ? `Code.gs answers as it should: ${cases.length + 2} questions.` : `${wrong} answer(s) are wrong.`);
process.exit(wrong === 0 ? 0 : 1);
