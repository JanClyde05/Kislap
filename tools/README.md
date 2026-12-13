# The tools

What builds, checks and packs Kislap, beside cargo. Each says at its head what it needs and
what it leaves; this page says which one to reach for.

## Checking

| Tool | What it does |
|---|---|
| `tools/check.ps1` | The regular check: every test there is, in twenty-two steps, about an hour and a half. `-Quick` for what needs no window. Run it before a version is packed |
| `tools/tests_ledger.py` | Writes `docs/TESTS.md`, the list of every test, and tells the check when one was never run |
| `tools/browser_check.py` | A real browser opens the page of an ESP32 board and speaks to it over a WebSocket |
| `tools/club/check.js` | The script of the Arcade Club's sheet, tried without Google |
| `tools/check_voice.py` | A recogniser writes down every recording of the voice from the bytes that are in the application. `--check` holds what it wrote against the words and the figures of each step (the step `voice`), `--again` works the comparison out again without listening, and `--try` tries the reading itself |
| `tools/kva.py` | The recordings of the voice, packed and unpacked as the application does it |
| `tools/byhand_ledger.py` | Writes `docs/CALCULATIONS.md`: every sum that is held against the bench, by hand and measured. `--check LOG` holds a run to the page, the sums and every figure; `--since REF` lists what is new, gone and moved since the page of another commit. It does not write the page over a figure that moved without a reason in `tools/sums-moved.txt` |
| `tools/sums-moved.txt` | The figures of the page of sums that moved from one version to the next, each with its reason. The page prints it at its end |
| `tools/bench_sheet.py` | Writes `docs/BENCH.md`, a sheet of readings to take on a real bench: fourteen circuits from the page of sums, each with what Kislap shows and room for what a meter shows. `--check` says when the sheet is no longer what the page of sums gives |
| `tools/cells_second.py` | The cells worked a second time, outside Kislap: the law of an alkaline cell written again from the papers, and held to what the handbook of its maker draws. `--check` ends with 1 when a figure leaves its band, and the regular check runs it so; `--sources FOLDER` says whether the sheets in a folder are the ones the figures were read from |
| `tools/laws_ledger.py` | Counts the books of every circuit the tests ran: the most that collected at a node, in a part or inside an amplifier, and whether the power into each part was its heat and what it stores. The step `laws` |
| `tools/second_opinion.py` | A second opinion: every circuit the unit tests ran, written down the way SPICE reads one, and ngspice, a solver other people wrote, asked about each. At rest it is asked twice, held where Kislap has it and left to itself; a circuit that still moved is run there from nothing. It says how many agree, names the ones that differ, and tries itself on a wire that is moved. The step `second`; it is left out where ngspice is not on the computer (`tools/local.py` says where it is) |
| `tools/figures_ledger.py` | Writes `docs/FIGURES.md`: what every circuit that comes with Kislap gives, wire by wire, to its fourth place. `--check LOG` holds a run to the page of the version before; a figure that moved is written into `tools/figures-moved.txt` with its reason (`--why`), or it is a fault. The step `figures` |
| `tools/soak.py` | The tests of one crate a hundred times over, each round on a computer that is busy in another of nine ways, and with `--alone` every test once in a process of its own: for the test that fails one time in a hundred. `--ignored` takes in the tests the usual run leaves out, and `--out FOLDER` keeps what failed. No step of the check: a crate takes an hour |
| `tools/docs_check.py` | What is written about Kislap against Kislap: the version in every place that says it, every link and picture, every tool on this page, the lengths of the listing. `--try` tries the search itself |
| `tools/deps_check.py` | The crates Kislap is built from against the list of RustSec. `tools/deps-known.txt` has what was looked at and is left, each with its reason |
| `tools/clippy-baseline.txt` | The most that clippy may remark on: the step `style` holds the code to it |

## Handing it out

| Tool | What it does |
|---|---|
| `store/update.ps1` | Everything for an update in the Microsoft Store: the build, the package, the page of the steps. `store/README.md` is the whole of it |
| `tools/make_msix.py` | The package for the Store, into `store/upload` |
| `tools/make_store_page.py` | The page an update is sent from, `store/upload/update.html`, out of `store/LISTING.md`, held against the listing as it was last sent in (`store/SENT.md`, which `--sent` writes) |
| `tools/make_store_pictures.py` | The screenshots and the logos of the listing, into `store/pictures` |
| `tools/make_trailer.py` | The trailer of the listing, `store/upload/Kislap-trailer.mp4`, out of the film of the lesson `showcase`, and the two pictures the Store asks for with it, in `store/pictures` |
| `tools/make_notices.py` | The licences of everything Kislap is built on: they go with every copy |
| `tools/make_setup.ps1` | The installer, `dist/setup/Kislap-Setup.exe`, from `tools/setup/kislap.iss` |
| `tools/publish_installer.py` | The installer on GitHub, as a release. The button of the website asks GitHub for the file of the newest release, so that Netlify, which counts what it sends, never sends it. Without `--go` it only says what it would do |
| `tools/make_site.ps1`, `tools/make_site_pictures.py` | The website in `site/`: its fonts and what it says of the installer; and its pictures, Kisla as she moves, and its film, which is the trailer made smaller |

## Making what is built into the program

Each of these writes files that are kept in git, so that building Kislap needs none of the
programs they use. They are run when what they are made from has changed.

| Tool | What it makes | From |
|---|---|---|
| `tools/make_voice.py` | The voice of the lessons, `assets/voice`, and the list of it | The words of the lessons in `tour.rs` |
| `tools/make_firmware.py` | The programs of the Arduino boards, `assets/firmware` | The sketches there, with the Arduino compiler |
| `tools/make_pic.py` | The programs of the PICs | Their sources, with mikroC |
| `tools/make_esp.py` | The lists of the core and the libraries of the ESP32 family, and its sketches compiled again | `assets/esp`, with the compiler of the Arduino IDE |
| `tools/make_logo.py` | The mark and the icon in every size | Drawn in code |
| `tools/kicad_footprints.py` | `docs/FOOTPRINTS.md`: the cases of the parts against KiCad's | The footprint libraries of KiCad |

## Films

| Tool | What it does |
|---|---|
| `tools/make_films.py` | A film of every lesson, for YouTube, into `videos/` |
| `tools/make_showcase.py` | The film that shows the whole of Kislap, into `videos/` |

## Keeping the computer tidy

| Tool | What it does |
|---|---|
| `tools/tidy.ps1` | Frees what building leaves behind in `target-next`: it came to 80 GB in three days |
| `tools/local.py` | Says where the programs are that are not part of the project (the voice, the ears): `tools/local.json`, which git does not keep |

`tools/club/` is the script that goes on the club's sheet, and how it is put there.
`tools/setup/` is what the installer is made of. `tools/gh/` and `tools/voice/` are programs
of other people, fetched to this computer and not kept in git.

## Where what they make goes

| Folder | What is in it | In git |
|---|---|---|
| `store/upload/` | The package for the Store and the page of the steps: the newest, and nothing else | no |
| `dist/try/` | The program by itself, the newest, to try or to hand to somebody | no |
| `dist/setup/` | The installer | no |
| `dist/old/` | Packages and programs of earlier versions | no |
| `target-next/` | Where the work on the next version is built | no |
| `target/` | Where the Kislap its owner runs was built: left alone. `target/voice` has the recordings the voice of the lessons was made from: move it out before `target` is ever cleared | no |
