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
// TELL_NAME is the one setting that is a yes or a no.
function script(settings, google) {
  let text = code;
  for (const [name, value] of Object.entries(settings)) {
    const empty = name === 'TELL_NAME' ? 'const TELL_NAME = true;' : `const ${name} = '';`;
    if (!text.includes(empty)) {
      throw new Error(`Code.gs has no setting ${name} as it comes`);
    }
    text = text.replace(empty, name === 'TELL_NAME' ? `const TELL_NAME = ${value};` : `const ${name} = '${value}';`);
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
// A member is told the name in their own row, and nobody else's.
const JUAN = '{"kislap":1,"member":true,"name":"Juan dela Cruz"}';
const MARIA = '{"kislap":1,"member":true,"name":"Maria Clara"}';
const cases = [
  // An address, however its capitals are typed, and with the space a form leaves.
  ['juan.delacruz@gmail.com', JUAN],
  ['  Juan.DelaCruz@GMAIL.com', JUAN],
  ['maria@example.org', MARIA],
  // An ID number, with its dash, without it, and with a space.
  ['21-00123', JUAN],
  ['2100123', JUAN],
  ['21 00123', JUAN],
  ['2022-00456', MARIA],
  ['23-00789', '{"kislap":1,"member":true,"name":"No Address"}'],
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
hold('checkSetup', said.includes('Email Address, Student ID No.') && said.includes('Entries found: 5') && said.includes('told their name, from: Full name'), said);

// The name can be kept in the sheet: then nothing but yes or no leaves it.
const quiet = script({TELL_NAME: 'false'}, standIns(SHEET));
hold('a name that is not told', ask(quiet, '21-00123') === YES, ask(quiet, '21-00123'));
said = setup(quiet);
hold('checkSetup where the name is not told', said.includes('TELL_NAME is false'), said);

// A sheet with the name in two columns, and columns that are not the member's name.
const TWO = [
  ['Timestamp', 'Last Name', 'First Name', 'Middle Name', 'Nickname', 'Name of School', 'Email', 'ID No.'],
  ['12/1/2026', 'Dela Cruz', '  Juan  Miguel ', 'Pascual', 'JM', 'Cagayan State University', 'jm@example.org', '21-00123'],
  ['12/2/2026', 'Clara', '', '', '', 'CSU', 'maria@example.org', '22-00456'],
];
const two = script({}, standIns(TWO));
hold('a name in two columns', ask(two, 'jm@example.org') === '{"kislap":1,"member":true,"name":"Juan Miguel Dela Cruz","first":"Juan Miguel"}', ask(two, 'jm@example.org'));
hold('a name with its first part left empty', ask(two, '22-00456') === '{"kislap":1,"member":true,"name":"Clara"}', ask(two, '22-00456'));

// A sheet that asks for the name with the family name first.
const TURNED = [
  ['Name (Last Name, First Name, M.I.)', 'School / Personal Email', 'Student ID Number'],
  ['DELA CRUZ, Juan Miguel P.', 'jm@example.org', '21-00123'],
  ['Clara, Maria', 'maria@example.org', '22-00456'],
];
const turned = script({}, standIns(TURNED));
// The family name loses its capitals as it goes behind: they marked which part it was.
hold('a name written family name first', ask(turned, '2100123') === '{"kislap":1,"member":true,"name":"Juan Miguel P. Dela Cruz","first":"Juan Miguel"}', ask(turned, '2100123'));
hold('the same without a middle letter', ask(turned, 'maria@example.org') === '{"kislap":1,"member":true,"name":"Maria Clara","first":"Maria"}', ask(turned, 'maria@example.org'));
hold('a stranger is told no name', ask(turned, 'pedro@example.org') === NO, ask(turned, 'pedro@example.org'));

// A sheet without a column for a name: a member is in, and is told none.
const BARE = [['Email', 'ID number'], ['juan@example.org', '21-00123']];
const bare = script({}, standIns(BARE));
hold('a sheet without names', ask(bare, 'juan@example.org') === YES, ask(bare, 'juan@example.org'));
said = setup(bare);
hold('checkSetup on a sheet without names', said.includes('no column has a heading for one') && said.includes('NAME_COLUMN'), said);

// A sheet as people fill one in: names in capitals and in small letters, what follows a
// name, initials, and columns with "name" in their headings that are not the member's.
const SHOUTED = [
  ['Full Name (as shown on your School ID)', 'Name Extension (Jr., Sr., III)', 'In-Game Name', 'GCash Account Name', 'School / Personal Email', 'Student ID Number'],
  ['SANTOS, MARIA CLARA B.', '', 'sparky', 'M. SANTOS', 'maria@example.org', '21-00001'],
  ['juan dela cruz', 'Jr.', 'jdc', '', 'juan@example.org', '21-00002'],
  ['DELA CRUZ, PEDRO, JR.', '', '', '', 'pedro@example.org', '21-00003'],
  ["MA. CRISTINA O'BRIEN-REYES III", '', '', '', 'cristina@example.org', '21-00004'],
  ['JC DE LEON', '', '', '', 'jc@example.org', '21-00005'],
  ['PEÑA, NIÑO', '', '', '', 'nino@example.org', '21-00006'],
  ['Jose Rizal, Sr.', '', '', '', 'jose@example.org', '21-00007'],
  ['McArthur, Leigh-Anne', '', '', '', 'leigh@example.org', '21-00008'],
  ['GO, JR ANTHONY P. JR.', '', '', '', 'jr@example.org', '21-00009'],
  ['Jan Clyde B. Talosig', '', '', '', 'jan@example.org', '21-00010'],
  ['JOHN PAUL A REYES', '', '', '', 'john@example.org', '21-00011'],
  ['J. Robert Cruz', '', '', '', 'robert@example.org', '21-00012'],
];
const shouted = script({}, standIns(SHOUTED));
for (const [id, name, first] of [
  ['maria@example.org', 'Maria Clara B. Santos', 'Maria Clara'],
  ['juan@example.org', 'Juan Dela Cruz', ''],
  ['pedro@example.org', 'Pedro Dela Cruz Jr.', 'Pedro'],
  ['cristina@example.org', "Ma. Cristina O'Brien-Reyes III", ''],
  ['jc@example.org', 'JC De Leon', ''],
  ['nino@example.org', 'Niño Peña', 'Niño'],
  ['jose@example.org', 'Jose Rizal Sr.', ''],
  ['leigh@example.org', 'Leigh-Anne McArthur', 'Leigh-Anne'],
  ['jr@example.org', 'JR Anthony P. Jr. Go', 'JR Anthony'],
  // The given names are what stands before the letter of the middle name, where there is one.
  ['jan@example.org', 'Jan Clyde B. Talosig', 'Jan Clyde'],
  ['john@example.org', 'John Paul A Reyes', 'John Paul'],
  ['robert@example.org', 'J. Robert Cruz', ''],
]) {
  const expected = JSON.stringify(first ? {kislap: 1, member: true, name, first} : {kislap: 1, member: true, name});
  hold(`the name of ${id}`, ask(shouted, id) === expected, `${ask(shouted, id)}, and not ${expected}`);
}
said = setup(shouted);
hold('checkSetup on a sheet with other names in it', said.includes('told their name, from: Full Name (as shown on your School ID)') && !said.includes('Game') && !said.includes('GCash') && !said.includes('Extension'), said);

// The club says which column holds the name: that one is read, whatever its heading, and
// a heading that is not in the sheet tells nobody a name and says so.
const named = script({NAME_COLUMN: ' gcash account name '}, standIns(SHOUTED));
hold('the column the club names', ask(named, 'maria@example.org') === '{"kislap":1,"member":true,"name":"M. Santos"}', ask(named, 'maria@example.org'));
said = setup(named);
hold('checkSetup with the column the club names', said.includes('told their name, from: GCash Account Name'), said);
const misnamed = script({NAME_COLUMN: 'Pangalan'}, standIns(SHOUTED));
hold('a column that is not there', ask(misnamed, 'maria@example.org') === YES, ask(misnamed, 'maria@example.org'));
said = setup(misnamed);
hold('checkSetup with a column that is not there', said.includes('no column has the heading that stands in NAME_COLUMN, "Pangalan"'), said);

// A name is written as a name is, unless it was typed with both kinds of letter.
for (const [typed, written] of [
  ['JAN CLYDE TALOSIG', 'Jan Clyde Talosig'], ['jan clyde talosig', 'Jan Clyde Talosig'], ['Jan Clyde TALOSIG', 'Jan Clyde TALOSIG'],
  ['dela Cruz', 'dela Cruz'], ['DE LOS SANTOS', 'De Los Santos'], ['AJ', 'AJ'], ['JAY-R', 'Jay-R'], ['STA. MARIA', 'Sta. Maria'],
  ['GO', 'Go'], ['UY', 'Uy'], ['JUAN P.', 'Juan P.'], ['JUAN III', 'Juan III'], ['', ''], ['21-00123', '21-00123'],
]) {
  hold(`"${typed}" as it is written`, own.asWritten(typed) === written, `${own.asWritten(typed)}, and not ${written}`);
}

// Which headings are a member's name.
for (const [heading, holds] of [
  ['Name', 'full'], ['Full Name', 'full'], ['Complete name', 'full'], ['First Name', 'first'], ['Given name', 'first'],
  ['Last Name', 'last'], ['Surname', 'last'], ['Family name', 'last'], ['Name (Last, First, M.I.)', 'full'],
  ['Nickname', ''], ['Username', ''], ['Middle Name', ''], ['Name of School', ''], ["Mother's name", ''],
  ['Team name', ''], ['Email Address', ''], ['Student ID Number', ''],
  // What stands in brackets or after a colon explains the heading.
  ['Full Name (as shown on your School ID)', 'full'], ['Complete Name (ex. Dela Cruz, Juan A.)', 'full'],
  ['Complete Name (starting with your family name)', 'full'], ['Name: Last Name, First Name, M.I.', 'full'],
  ['[Required] Full Name', 'full'], ['Last Name (Surname)', 'last'], ['First Name (Given Name)', 'first'],
  ['Name (First Name)', 'first'], ['Name (Last Name)', 'last'], ['School (name of your university)', ''],
  ['Middle Name (not your first name)', ''], ['First and Middle Name', 'first'],
  // Whose name it is.
  ["Student's Name", 'full'], ['Name of Student', 'full'], ['Your name', 'full'], ['Name / Pangalan', 'full'],
  ['Name Extension (Jr., Sr., III)', ''], ['Suffix', ''], ['Preferred name', ''], ['In-Game Name', ''], ['IGN', ''],
  ['Facebook Name', ''], ['Discord name', ''], ['GCash Account Name', ''], ['Name of Parent / Guardian', ''],
  ["Adviser's Name", ''], ['Name and Section', ''], ['Event name', ''], [null, ''], ['', ''],
]) {
  hold(`the heading "${heading}"`, own.holdsName(heading) === holds, `${own.holdsName(heading)}, and not ${holds}`);
}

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
hold('a project of its own, a member', ask(apart, '21-00123') === JUAN, ask(apart, '21-00123'));
hold('a project of its own, a stranger', ask(apart, 'pedro@example.org') === NO, ask(apart, 'pedro@example.org'));
said = setup(apart);
hold('checkSetup in a project of its own', said.includes('Entries found: 5'), said);
unread('a project of its own that was not given the ID', script({}, standIns(SHEET, {belongs: false})), 'SHEET_ID is empty');
unread('an ID that opens nothing', script({SHEET_ID: 'another-id'}, standIns(SHEET, {belongs: false})), 'could not be opened');

// Too little is not looked up at all, and so is answered even where the list cannot be read.
hold('too little, where the list cannot be read', ask(script({}, standIns(SHEET, {belongs: false})), '21') === NO, 'it was looked up');

console.log(wrong === 0 ? `Code.gs answers as it should: ${asked} questions.` : `${wrong} answer(s) are wrong.`);
process.exit(wrong === 0 ? 0 : 1);
