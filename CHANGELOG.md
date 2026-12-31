# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Until 1.0, minor versions (0.x) may contain breaking changes; they are always
listed under a **Changed** or **Removed** heading.

## [Unreleased]

## [0.9.1] - 2026-12-31

### Added

- **A fifth template, `owl`** (#162): a crescent moon, two stars and a horned
  owl on a branch, drawn by @NoctuaCoder. `mossaic-art --template owl` draws
  it in 77 days and 216 commits.
- **A sixth template, `moon-watchers`** (#163): two cats sitting together
  beneath a crescent moon, surrounded by hearts and stars, drawn by
  @dawn2cool. `mossaic-art --template moon-watchers` draws it in 105 days and
  296 commits.

### Changed

- **Newer dependencies** (#159, #161). `serde_json` 1.0.157 replaces a version
  with three published vulnerabilities (RUSTSEC-2026-0649, 0650 and 0659).
  0.9.0 is not affected: two of them need an optional feature of `serde_json`
  that mossaic does not switch on, and the third needs a map with `bool` keys,
  which mossaic does not read. `serde` and `pin-project-lite` leave versions
  that were yanked from crates.io. `chrono` is no longer maintained and stays
  for now: no vulnerability is known, and its `NaiveDate` is part of the
  library's public functions.

## [0.9.0] - 2026-10-30

### Added

- **`--cells STYLE`** (#142): start the chart in a cell style — `auto`,
  `pixel`, `rounded`, `snug`, `squares`, `grid`, `spaced`, `blocks`, `slim` or
  `compact`, the names the legend prints. A font with no block sextants meant
  pressing `d` on every launch to get off rounded; `mossaic-glyphs`, the
  check for exactly that font, now names `--cells squares`. `Options` gains a
  `cells` field for library users.

- **`mossaic-art --future`** (#125). `--write` now refuses to date commits
  after today without it, explains why, and points at `--save` and
  `--track`; docs/ART.md's first example takes that route.

- **`--track` names a ceiling for today** (#127): "4 to go, and no more than
  4, or every other letter day costs more" — and the same on a day outside
  the text when no background is drawn.

- `mossaic::github::QUERY` and `mossaic::art::{writable, price_picture,
  picture_commits, Priced}` are public.

### Changed

- **`mossaic` exits 1 when something fails, and 2 only for a wrong command
  line** (#138). Network errors, an unknown user, an unreadable `--file` and
  a PNG that could not be written all used to exit 2, the same as a typo.

- **`github::whoami` returns `Result<String, NoUser>`** instead of an
  `Option` (#133), so a caller can tell a missing `gh` from a signed-out one.
  `calendar::demo_as_of` and `png::encode` are new.

- **termlens 0.11** for the PTY suite, and the vendored skill with it. 0.11
  is termlens's stability candidate: from it no promised item changes
  incompatibly before its 1.0, so this requirement should hold for a while.

  Its one breaking change lands here as a simplification.
  `Screen::unsupported()` returns a view instead of a slice of `Arc<str>`,
  and `unsupported_overflow()` folds into it — so the pinned list and "the
  record is not truncated" are now **one** assertion in
  `tests/emulation.rs`, because the view compares equal to a slice only
  when the retained shapes match *and* nothing overflowed the bound. The
  `Vec<String>` helper that existed to make the comparison possible is
  gone.

### Fixed

- **A terminal reply that arrived after the start-up probe was read as
  keystrokes** (#140). On a slow link the answers came in after the 250 ms
  deadline, and crossterm read the background colour as Alt+`]` (next year)
  followed by `r` (reload) and two `d`s (cell style): a dark kitty over ssh
  started in snug cells, with no pixels and a guessed theme. The probe now
  waits 500 ms, and a terminal that has started answering by then gets a
  second window to finish; anything later still is recognised as a reply and
  swallowed up to its terminator, and keys carrying Alt no longer act as
  their plain letter.

- **A terminal that did not report its background got white text on white**
  (#141). The appearance fell back to dark, so on a light terminal that did
  not answer `OSC 11` — every native Windows run, mosh, multiplexers that do
  not forward it — the header, the month labels and the footer were `#f0f6fc`
  at about 1.07:1. Text is now drawn in the terminal's own colour (dimmed for
  the quieter lines) and only the cells keep GitHub's; the help overlay says
  the background was not reported and offers `--theme light`. Sixel edges are
  no longer blended into a dark canvas that was only a guess: they are cut
  hard instead. The README no longer lists Windows Terminal among the
  terminals found automatically — on Windows nothing is asked, so it needs
  `--graphics sixel --cell WxH`.

- **In a small window the way out was the first thing to go** (#139). The
  demo's and a file's source label trimmed `q quit` off the footer before
  itself (56×24 showed only `? help · demo — …`); at 80×18 the note pushed
  the footer off, and at 60×14 and 40×10 there was neither a footer nor any
  word of why. A short window now gives up the statistics, then the spacing,
  the detail line and the legend, and keeps the note and the keys; below
  59×14, where no chart fits beside them, it says `terminal too small (needs
  59×14) — q quits`. A style asked for that is taller than the window loses
  its bottom rows instead of the footer. The failure screen offers `u` only
  where it works — not for `--file` or `--demo` — and the tooltip's `▼` no
  longer overwrites a letter of the month label beneath it.

- **Pixel cells forced into a narrow window drew nothing** (#142). After `d`
  at under 112 columns the grid and the legend were blank, no image was sent
  at all, and the undrawn days still answered the mouse. The weeks that fit
  are drawn now, clipped at the edge as text is, and only those are days to
  the mouse. `d` from any style that does not fit goes to the best one that
  does rather than on round the cycle, which could be wider still. A terminal
  that speaks kitty or sixel but does not report its cell size is told to
  pass `--cell WxH` — under the legend and in the help overlay — where before
  the hint appeared only for a forced `--graphics`, and the overlay suggested
  another terminal.

- **The art editor and `mossaic-glyphs` always sent truecolour on a dark
  theme** (#143). `env -u COLORTERM mossaic-glyphs --color always` wrote
  `\e[38;2;21;27;35m`, so the checker for terminals without truecolour —
  Terminal.app among them — showed colours the chart never draws there. Both
  now take the chart's palette: the 256-colour ramp unless `COLORTERM` says
  otherwise, and the light theme on a terminal that reports a light
  background. To know that, `mossaic-art --draw` and an interactive
  `mossaic-glyphs` now ask the terminal as the chart does, and the editor
  drops a reply that arrives late rather than painting its digits.
  `draw::palette_over` and `term::LateReplies` are new for library users.

- **`mossaic-art --write` into an existing repository deleted its files and
  moved its branch** (#124). It started a new root and ran `git reset --hard
  main` on whatever was checked out, so uncommitted work was lost and the
  previous history survived only in the reflog; a second write into the
  same repository then failed. It now appends to `main`, refuses a work tree
  with uncommitted changes or a branch other than `main` (saying what to
  run), and moves the files forward as a fast-forward that never overwrites
  anything.

- **`--background` with `--commits` under 4 promised shades the year would
  not have** (#126). Below a busiest day of 4 the background lands a level
  or more brighter than asked, so it is now refused, naming 4. Over
  `--merge` the background is priced against the peak the drawing will
  really have, and when the letters would not clear it the refusal names a
  count that does.

- **A picture's `--commits N` priced the brightest day at `⌊3N/4⌋ + 1`, not
  `N`** (#126). The level-4 days now get `N`, so the year's peak is the one
  every darker shade was priced against. The default of 4 is unchanged.

- **A picture drawn over `--merge` ignored the calendar** (#129). It is now
  topped up to its shades against the year's real peak, and the preview says
  what it draws over, the peak after the merge, and how many days already
  lit cannot be put right.

- **A picture's `--backfill` disagreed with `--track` and with text** (#130).
  It committed today as well as the days past, gave no warning before
  writing into a year that cannot be drawn cleanly, and without `--repo`
  did not refuse. Pictures and text now share one backfill.

- **`--image` drew nothing for a light shape on transparency, and a solid
  block with `--invert`** (#128). A transparent pixel is now no ink either
  way, and an image that comes out empty is refused with a hint to try
  `--invert`. A PNG whose header claims more pixels than its data holds is
  refused before anything is allocated; a 67-byte file claiming
  60000×60000 used to abort the process.

- **Hand-edited `.art` files and template names** (#131): a `# comment`
  after a shade row, a leading byte-order mark, and an all-dark row
  stripped to an empty line are read rather than refused (or the error names
  the empty lines); `--template Dragon` finds `dragon`; text such as
  `STRAßE` is drawn the way it is saved; `--track WORD` says it took the word
  as the user; and a saved picture plan refuses `--top` and `--background`
  as a named picture does.

- **docs/ART.md** (#132): the `♥` example, the eight-character note, the
  tracking prices and header now match what the tool prints, and the page
  carries the exact `gh api graphql` query that saves a `--merge` file, with
  the fields it needs. The user template directories are documented.

- **A bare `mossaic` blamed sign-in for every way `gh` can fail** (#133).
  Without `gh` installed it now says so, and how to install it; only when
  `gh` says nobody is signed in does it suggest `gh auth login`; anything
  else — offline, a proxy — passes `gh`'s own message through. It says
  `asking gh who you are…` on stderr before the call, which behind a proxy
  that never answers can take half a minute. `gh`'s multi-line errors no
  longer run together (`…gh auth loginAlternatively…`): line breaks become
  spaces. A failure in the chart wraps instead of being cut off at the edge.

- **`--png -` wrote a file called `-`** (#134). It now writes the PNG to
  stdout, and the `wrote …` status line always goes to stderr, so
  `--png /dev/stdout > chart.png` is a PNG rather than a PNG with a sentence
  in it. The `-` file that had been committed at the repository root since
  0.7.0, and shipped in the crate, is gone.

- **An option that takes a value swallowed the next flag** (#135).
  `mossaic --png --demo` fetched your real calendar into a file named
  `--demo`; it is now `--png needs a value; "--demo" looks like an option`.
  A value that really starts with a dash can be glued on (`--png=-x.png`);
  a lone `-` and a negative number are still values. This applies to
  `mossaic-art` and `mossaic-glyphs` too. A second login
  (`mossaic alice bob`) is refused rather than silently charting `bob`.

- **`--today` did not decide the year or the palette** (#136). The default
  year is now `--today`'s, so `mossaic octocat --today 2025-03-01` shows
  2025; the seasonal palette follows `--today` rather than the wall clock;
  and `--demo --today` shows `--today`'s year with the days after it still
  to come, instead of drawing and counting all of them. `--png` uses the
  default palette unless `--palette` is given, so an image no longer comes
  out orange in the last week of October — README's own hero command
  reproduces `art/pixel-cells.png` byte for byte again.

- **Every scroll-wheel step fetched a year from GitHub** (#137). A trackpad
  flick of six steps sent six GraphQL requests; the wheel now waits 150 ms
  after its last step before fetching, and a year already fetched this
  session is shown from memory. `r` still fetches again.

- **`mossaic > out.bin` drew into the file** (#138), leaving a blank terminal
  and kilobytes of escape codes. A stdout that is not a terminal is now
  refused, pointing at `--png FILE`. `kill -QUIT` restores the terminal as
  `INT`, `TERM` and `HUP` already did. `--help`'s key list gains `u`,
  `Home` and `End`.

- **The Action's example workflow could not run** (#145).
  `action/track.example.yml` — the file action/README.md says to copy — put
  `permissions:` on a step, which GitHub refuses outright. It is on the job
  now, with the `issues: write` the issue-comment step needs. CI runs
  actionlint over it and the workflows, since zizmor never checks the schema.

- **The Action's `version` input takes `v0.8.1`** (#145), the spelling of the
  `uses:` ref beside it, instead of failing in `cargo install` as "not a
  valid SemVer requirement".

- **The Action's email recipe** (#145) converts the Markdown report to HTML
  rather than sending it as one run-on paragraph, gives `from:` an address,
  and is pinned by commit in the README as in the example. The README's
  examples pass outputs through `env:`, as its own advice says to, and the
  `text` input's description lists the whole font rather than five
  characters of it.

- **The release's semver check had never run** (#144). crates.io refuses a
  request without a User-Agent with 403, and the probe sent none and read
  every answer but 200 as "not published yet" — so every release from 0.1.1
  to 0.8.1 skipped it and went green. It sends one now, skips only on a 404,
  and fails on anything else.

- **The download instructions work on macOS** (#146). The Quickstart's
  one-liner used GNU tar's `--wildcards`, which macOS's tar does not have,
  and left the binaries in the current directory; it now works with both and
  puts them on `PATH`. The checksum step uses `shasum -a 256 -c`, which
  macOS has, and the README no longer says Windows ships for arm64.

- **Docs that had drifted from what they describe** (#147).
  docs/RELEASING.md covers every job a tag runs, both tokens a release needs
  to finish (`HOMEBREW_TAP_TOKEN`, `TESTING_REPO_DISPATCH_TOKEN`), recovery
  by dispatching `binaries.yml`, and a check after the run. The README's
  `--track` sample is the report the `--background 1` plan above it prints,
  `--backfill` without `--write` is captioned as the dry run it is, and the
  sextant fallback's width is three columns a week, not two. The bug
  template points at `--version` and counts `--capabilities` right;
  CONTRIBUTING and AGENTS.md say what `-- --ignored` runs; CONTRIBUTING's
  dragon is quoted from the file. install.yml no longer claims a weekly run
  its disabled schedule does not make.

## [0.8.1] - 2026-09-08

A chart that was not moving stopped saying so twelve times a second, and the
suite gained the check that tells it whether any of its other assertions can
be trusted.

### Fixed

- **An idle chart repainted on a timer, whether or not anything had changed**
  (#102). `app.redraw` gated only the full clear, not the draw beneath it, so
  the loop bracketed and drew on every 80 ms tick for the life of the process:
  a DEC 2026 open/close pair on the wire about twelve and a half times a
  second for a picture nobody was changing. Measured at 244 repaints over a
  twenty-second idle wait, against 2 immediately after load; now 0.

  It draws when something changed instead — input, the full-clear flag, or a
  fetch landing, which is the one model change no event announces and is
  detected by watching `Load::Loading` leave. The loading spinner is the
  exception that shapes the guard: it turns off the frame counter with no
  event behind it, so a fetch in flight keeps the loop painting.

  Nothing on screen differs. The one accepted cost is that `today()` reads the
  clock when `--today` is absent, so a chart left open across midnight no
  longer corrects itself on the next tick — any key does it, and the
  alternative was a wakeup every 80 ms forever.

### Changed

- **The `termlens` dev-dependency moves to 0.9 → 0.10.1**, with the `regex`
  and `serde` features. The upgrade cost three call sites: `drag` now takes
  four column-first arguments instead of two coordinate pairs, so a transposed
  `find` result cannot be handed to it by mistake. Nothing that ships is
  touched.

- **`tests/emulation.rs` pins what the emulator drops**, which is the
  invariant every other test here rests on. Each of them asserts against a
  grid a VT emulator produced from mossaic's bytes, so a sequence that
  emulator does not implement makes the grid quietly wrong and every
  assertion in the repository a claim about a plausible-looking fiction.
  0.10 made it checkable, and the answer is the same in all three rendering
  modes — text cells, kitty and sixel: one `SGR 59`, underline colour, which
  changes no cell. Pinned exactly, because anything joining that list might
  change one.

- **`tests/cli.rs` drives `termlens-cli`** against mossaic's own screens —
  saved, rendered to SVG with every truecolour the chart chose still in it,
  and diffed. `#[ignore]`d, because a `cargo test` that installs a tool
  behind a contributor's back is a surprise this crate should not spring; CI
  runs it by name, as it already does for the tests needing `gh`.

- **The vendored termlens skill is refreshed to 0.10.1**, and
  `check-skill-version.sh` now fails when that copy and the dependency
  disagree on major.minor. Nothing can diff the copy against upstream — the
  published crate does not ship the skill — but the two versions agreeing is
  exactly the drift that happens.

## [0.8.0] - 2026-09-06

One finding, filed from the repository that consumes this one: the tracker
withheld its answer from exactly the plans that could still act on it.

### Fixed

- **A picture was never offered a better placement, even when one drew it
  cleanly** (#97). `--track` on a picture passed `None` where the text path
  passed a real sweep, so the tool said *"cannot be drawn cleanly"* and stopped
  — for the one verdict a reader cannot answer by contributing more. The
  reasoning at the call site was that a picture "is usually the full width of
  the year, so there is no column to move it to", which is true of the four
  shipped templates and wrong about every picture narrower than the year — the
  shape `docs/ART.md` and #57 ask contributors to draw. The overhang it was
  guarding against is now *measured*, so a full-width template still gets no
  suggestion, for the reason rather than by refusing to look.

  Found on a live plan: `vyncint/contribution-art` draws an eleven-column heart
  and posts the report to a public issue. Five days inside the picture picked up
  ordinary contributions after the plan was made, so every day it published
  "this year is lost" when what it meant was "move it two columns right".

### Added

- **`suggested-start-week` and `suggested-holes` Action outputs**, so a
  workflow can act on the answer rather than read it. `suggested-holes` of `0`
  means that column draws the plan cleanly.

### Changed

- **A suggestion prefers a column that has not begun**, when several cost the
  same number of holes. A clean column in March is arithmetic, not advice: the
  only way to draw there is `--backfill` into days months gone. This is not a
  corner case — an eleven-column picture in a fifty-three column year can have
  nine placements costing zero holes, and ranked by column alone the answer is
  always the one in January. Holes still win outright; the preference only
  breaks ties, because back-dating is a thing this tool does and unlighting a
  day is not. Applies to text as well as to pictures.
- **A clean column is described as one.** `--start-week 37 draws it cleanly.`
  rather than "would leave 0 holes instead of 5" — arithmetic the reader had to
  finish before knowing it was the answer to their problem. The `holed` headline
  carries it too, which is where it was most missing: that line is the Action's
  `headline` output and the subject of the issue the shipped consumer opens.
- **`plan::best_start_week` takes a `today`**, and `plan::best_start_week_of`
  is its canvas twin. Breaking for anything calling the library directly; the
  binaries and the Action are unaffected.

## [0.7.0] - 2026-09-06

Twenty findings and one security advisory, all reported against 0.6.3 with a
measured reproduction. The thread through most of them: something the tool
accepted, or printed, or counted, and then did other than what it said.

### Security

- **Escape sequences in a `.art` header reached the terminal, the saved plan
  and the Action output** ([GHSA-jp9f-97rv-j4hx]). The three header fields —
  `# name:`, `# author:`, `# description:` — were printed exactly as the file
  wrote them, while every other piece of untrusted text went through
  `printable()` where it enters, which is the rule `src/lib.rs` states in as
  many words. A `.art` file is the one thing this project asks strangers to
  send: #57 invites it and CONTRIBUTING §11 makes the review path "open the
  file with `mossaic-art`", so a reviewer running `--matrix theirs.art`, or
  anyone running `--list-templates`, executed whatever the header said — a
  window-title change, an `OSC 52` clipboard write, or a cursor-position query
  whose reply is typed back into the shell once the tool exits. Nothing warned,
  because the point of an escape sequence is that it is not displayed, and
  `--no-colour` suppressed it on no path. It travelled: through `--save` into
  the plan and back out raw on reload, through `--format json`'s `headline`,
  through `--format markdown` into `$GITHUB_STEP_SUMMARY`, and out of the
  Action's `headline` output. `build.rs` embeds `art/templates/*.art`, so a
  merged template would have shipped its payload to every user on every
  listing. Now cleaned in the `Canvas` meta reader — one place, covering every
  downstream printer — and bounded to 200 characters, since an unbounded
  `# name:` produced a 200,061-byte first output line.

### Added

- **The terminal is given back on a signal.** Under a pty, `kill -INT`,
  `-TERM` or `-HUP` on either binary emitted *zero bytes*: the shell was left
  inside the alternate screen with mouse tracking on, ECHO/ICANON/ISIG off and
  no working Ctrl-C, curable only by typing `reset` blind. `mossaic-art --draw`
  had no panic hook either. Both now share one `restore` module, and the
  process still reports as killed by the signal. Reported in #82.

- **`start-week` and `columns` outputs on the Action**, and the placement in
  the tracking header in both formats. action/README.md told readers "the
  report prints the placement it used on its second line" — the only guard the
  project offers against the one failure it calls silent and confident,
  adopted by the consumer as its stated safety net — and no line in either
  format carried it. Reported in #88.

### Changed

- **`--png`, `-o` and `--format` are refused where they do nothing.** Each was
  accepted in every mode and honoured in one, at exit 0 with an empty stderr
  and no file: `mossaic-art --template dragon --png preview.png` in a workflow
  printed a cheerful report and produced nothing. #26 settled this principle
  and enumerated three other flags; these were missed. Reported in #85.

- **A plan's every key is checked, not just every value.** `background: 99`
  was refused by name and `backgruond: 2` was accepted in silence, applying
  the default — about 290 background days becoming keep-dark days, on the file
  that is the input to `--backfill --write`. The cost is the forward
  direction: a plan written by a newer mossaic is now refused too.
  docs/ART.md's "Saving the plan" says so. Reported in #89.

- **`--commits` is described as pricing the brightest day**, which is what it
  does. "commits per lit day" applied to the shipped dragon predicts 584 where
  the tool prints 442, and the help is the only description a `cargo install`
  user gets. Reported in #93.

### Fixed

- **A closed pipe is not a crash.** `mossaic-art --font | less` and quitting,
  `--list-templates | head`, `--format json | jq -e` with a jq that exits
  early: all ordinary, all a panic at exit 101. `--png` was the one with a
  price — a valid, complete PNG on disk and a status of 101, so a wrapper that
  checks it deletes the file and retries. Reported in #83.

- **The hyphen the font draws can start a text.** `-` is listed three times in
  this project's own documents and `mossaic-art -` was `unknown option "-"`;
  reaching for `--` gave `unknown option "--"`, so the escape hatch named
  itself as the mistake. `--` now means the rest is positional, in the shared
  parser, so a dash-led login works in the chart too. Reported in #92.

- **The cost table counts the days the year has.** A full-width picture is 371
  cells against a year of 365, so the preview table disagreed with the header
  above it and with what `--write` makes — immediately after a note saying
  cells had been dropped. The legibility verdict came from the same raw
  canvas, so a picture that drew nothing inside the year still reported
  `shades 0 4 · ΔE 70, clear`. Reported in #78.

- **The chart header counts what has happened.** It was the one figure
  `--today` did not move: reading the shipped calendar as of March printed
  December's 9,527 above a grid showing 2,043, beside "23 active days".
  Reported in #81.

- **`--track --save --format json` writes a document and nothing else.** The
  `saved …` confirmation was the single `println!` that could run ahead of it,
  at exit 0 with an empty stderr. Reported in #84.

- **A template that does not parse is named.** The skip is deliberate policy;
  the silence was not, and `--list-templates` is the command its own doc
  comment calls "the command you would reach for to find out which one is
  broken". `--template <stem>` now gives the parse error rather than "no
  template named", and a broken local file no longer silently shadows a
  built-in. Reported in #86.

- **A malformed `--file` is not blamed on `gh`.** The shared parser's only
  wording was "unexpected response from gh", on a run where gh never executed.
  Reported in #90.

- **The release builds its own binaries.** `binaries.yml` and `install.yml`
  sat on `on: release`, and GitHub raises no workflow-starting event for a
  release created with `GITHUB_TOKEN` — so neither had ever run from that
  trigger, and every release from 0.6.0 on had no binaries until somebody
  dispatched two workflows by hand. Reported in #73.

- **An empty CHANGELOG section fails before `cargo publish`.** The extraction
  ran only after the publish, so a blank section put the version permanently
  on crates.io and *then* failed the release. The script also tells "absent"
  from "present and empty", and the oldest section no longer absorbs the link
  block. Reported in #80.

- **The example workflow is audited.** `track.example.yml` tells you to copy
  it into a public repository of your own and was the one file the zizmor job
  never read: whoever followed it inherited workflow-level `issues: write` for
  every step, including one running a mutable tag on somebody else's
  repository. Reported in #87.

- **One Action run asks GitHub once per day.** The two `--format` calls each
  made their own query and their own `Local::now()`, so across a local
  midnight the gate and the message were about different days. Reported in
  #79.

- **`fail-on: holed` names the picture.** Its only message interpolated
  `text:`, which is empty for `template:`, `matrix:` and `image:`. Reported in
  #91.

- **The three plural sites 0.6.3 missed**, and the markdown sentence it
  reworded into nonsense — the verb moved in front of "inside the letters", so
  "already lit" became a clause on the letters rather than the days, on the
  path the Action publishes. The sixteen quoted blocks in README and
  docs/ART.md are regenerated, and a test now asserts in both directions that
  the tool prints what the pages quote. Reported in #94.

- **CONTRIBUTING names all five test files** and counts them correctly; §3 is
  four layers with the file named for each. It named two of five and was 39%
  under. Reported in #95.

## [0.6.3] - 2026-08-24

### Added

- **Three more templates**, so the catalogue is a catalogue: `wave` (one clean
  sine across the year), `pulse` (a heartbeat trace, a spike every few weeks)
  and `invader` (a space invader, centred). Each is 51 columns, which keeps
  every lit day clear of the two partial weeks at the ends of a year, and each
  is drawn in `{0, 2, 4}` — the only three shades no reader has to squint at.

- **Two gates on template art**, which matter now that
  [#57](https://github.com/vyncint/mossaic/issues/57) invites contributions.
  `every_template_reads_clearly` measures the closest pair of shades in every
  template and fails anything that is not *clear*: a picture using `2` and `3`
  looks two-toned in the `.art` file, because the digits differ, and reads as
  one flat colour on github.com. `no_template_overhangs_the_year` fails a
  template that loses a lit day off either end of any year. Both were checked
  against art planted to break them.

### Changed

- **`mossaic-art --help` is grouped rather than a list of thirty flags.** The
  options now sit under *what to draw*, *where it goes*, *tracking*, *making
  the commits* and *output*, with the usage and seven examples first. The
  colour-theory paragraph that lived inside `--background` moved to
  [docs/ART.md](docs/ART.md), where there is room to say it properly. Shorter
  overall (93 lines against 113) and no flag was dropped.

- **Counts read as English.** Every user-facing count said `1 template(s)`,
  `6 cell(s)`, `59 day(s)` — twenty-nine of them, on the first lines a new
  user reads and in the markdown the GitHub Action posts. They now agree with
  their number, verb included: *1 day is short*, *2 days are short*.

- **The description says what mossaic is.** It never mentioned the terminal.

### Fixed

- **The one shipped template no longer warns on every single year.** Drawing
  `--template dragon` printed `note: 6 cell(s) fell outside 2027 and were
  dropped` for 2025 through 2029 — and all six were *blank* margin, so nothing
  was lost. `Canvas::place` counted every cell that fell outside the year,
  lit or not. It now counts only the cells that would have been drawn, so the
  note appears when a shade is genuinely lost and stays quiet otherwise.

  Found by running the flagship path and reading what it printed.

- **A missing `--file` in a script names the file, not the terminal.** The
  chart claims the terminal before it reads the calendar, so
  `mossaic --file typo.json` in CI reported `needs an interactive terminal` —
  true, and no help at all in finding the typo. With a terminal the behaviour
  is unchanged: the error is shown *in* the chart with `r` to retry, which is
  better than exiting.

- **`--font` no longer tells its readers to edit `src/art.rs`.** It printed a
  note meant for contributors to everyone who ran it.

- **The two guidance messages line their columns up.** `could not detect a
  GitHub user` put one of its three suggestions two columns out, and the
  `--demo` line — the one that needs no account at all — came last. The
  missing-file message tried to align against an interpolated path, which
  cannot be done, and repeated back a path the reader had just typed.


- **`brew install vyncint/tap/mossaic`.** The formula is generated by the
  release itself from the checksums the archives produced, so it cannot
  describe an archive that was never built, and a hand-edit in the tap is
  overwritten by the next release rather than quietly kept.

  Verified by installing it: `brew audit --strict` is clean, `brew test`
  passes, and the three binaries plus a copy of the art templates land where
  the formula says.

### Fixed

- **A release's archives are never replaced once published.** The upload
  clobbered, so re-running the artifact build for an existing tag rebuilt and
  overwrote them — and Rust builds are not bit-for-bit reproducible, so the
  replacements had different checksums. Every checksum anyone had recorded
  became wrong, including the Homebrew formula's and including one somebody
  had written down to verify a download with.

  Found by re-running the workflow: the formula job reported "tap updated"
  where nothing should have changed, and the diff was four checksums.

  A re-run now fills in what is missing and leaves what is there alone, which
  is the case the workflow was built for. Replacing a genuinely corrupt asset
  means deleting it first, and that friction is deliberate.

- **The Intel-Mac binary is cross-compiled from Apple silicon** rather than
  built on a `macos-13` runner. Xcode's toolchain and SDK are universal, so an
  arm64 Mac produces an x86-64 binary with nothing but `rustup target add` —
  no sysroot, no linker configuration.

  The Intel runners are being wound down and it shows: on the v0.6.2 release
  this leg sat queued for forty-five minutes while every other target finished
  inside ninety seconds. A target nobody can schedule is a target that
  silently stops shipping.

  The job now asks `file` what it actually built, and fails if the answer is
  not the architecture the target names — a cross-build that quietly produced
  the host's architecture would pass every other check here and fail on the
  first machine that downloaded it.

- **The README briefly promised Homebrew before the tap existed**, and said
  so for an hour or two until it did. An install command that does not work
  is worse than one that is not offered; every route the README lists is now
  one that has been run.

- **The Windows binary is built.** The 0.6.2 release shipped Linux and macOS
  archives and no `.zip`: the build step had no `shell: bash`, and Windows
  runners default to PowerShell, where `"$TARGET"` expands to the empty string
  and `cargo build --target` is handed nothing. Every step is `bash` now.
- **Building the artifacts is re-runnable**, in `binaries.yml` rather than
  inside `release.yml`. Publishing to crates.io happens once and cannot be
  repeated; building an archive can fail for reasons that have nothing to do
  with the release, and when it does the fix must not be "cut another
  version". It fires on a published release, and by hand for any tag whose
  artifacts need rebuilding.

## [0.6.2] - 2026-08-23

### Added

- **Prebuilt binaries on every release**, for Linux, macOS and Windows on both
  x86-64 and arm64 — so using mossaic no longer needs a Rust toolchain.

  The reason is not convenience. The pitch for contributing a template is that
  it needs no Rust, because a template is a text file — and that pitch is false
  if the only way to *see* what you drew is `cargo install`. Somebody who does
  not write Rust should not have to install a compiler to draw a picture.

  Linux builds are **musl**, so they are statically linked and run on any
  distribution whatever its glibc: a binary downloaded today still starts next
  year. Every target builds on its own architecture rather than
  cross-compiling.

  Each archive carries the three binaries, both licences, the changelog, and a
  `templates/` directory to start from, with a `.sha256` beside it. Assets are
  uploaded under two names: the versioned one, which `cargo binstall` and the
  Homebrew formula look for, and an unversioned alias, because
  `releases/latest/download/<asset>` resolves by exact file name and a URL that
  is stable across releases therefore cannot contain the version.

### Changed

- **The `termlens` dev-dependency moves to 0.6.1**, which carries an
  `openpty` retry that had been written, merged and left unreleased. Without
  it this suite fails on macOS at sixteen threads with `Device not
  configured` — a PTY device the kernel has not finished recycling — at
  roughly one shard in ten. It is a test-harness fix and touches nothing that
  ships.

- **Refreshed the lockfile.** `cc` 1.4.3 → 1.4.4, `darling` 0.24.0 → 0.24.1
  (with `_core` and `_macro`), `either` 1.17.0 → 1.18.0, `log` 0.4.33 → 0.4.34,
  `uuid` 1.24.1 → 1.25.0. Four of those — `cc`, `darling`, `either`, `log` —
  are genuinely compiled; `uuid` is in the resolution but not the build.

  This matters only to the binaries. `cargo install mossaic --locked` builds
  what this file names, so refreshing it is what puts those versions in an
  installed `mossaic`. A library consumer resolves its own dependencies and is
  unaffected either way.

  `cargo deny check` passes on the new lockfile: advisories, bans, licences and
  sources all clean.

- **`generic-array` stays at 0.14.7, and cannot move.** `cargo update` reports
  0.14.9 as available, but `crypto-common 0.1.7` requires it *exactly*:

  ```
  generic-array = "=0.14.7"
      required by crypto-common 0.1.7
      ... digest 0.10.7 -> sha2 0.10.9 -> termwiz 0.23.3
      ... -> ratatui-termwiz 0.1.2 -> ratatui 0.30.2 -> mossaic
  ```

  0.1.7 is the newest of the 0.1 line, and the relaxed requirement only arrives
  in `crypto-common` 0.2, which needs `digest` 0.11, which needs `sha2` 0.11,
  which needs a `termwiz` that depends on it. None of that is this crate's to
  move.

  It is also never compiled here. `ratatui-termwiz` is an optional backend and
  mossaic uses crossterm, so nothing in that subtree — `generic-array`, `sha2`,
  `digest`, `termwiz` — reaches a build: `cargo tree` does not list it, and a
  full build produces zero artefacts from it against ratatui's ninety. The
  entry is in the lockfile because a lockfile records the whole resolution,
  optional branches included.

## [0.6.1] - 2026-08-23

### Fixed

- **A day the picture does not cover is reported as free, not as one that must
  stay dark.** Both a day the picture wants dark and a day outside it have a
  `need` of zero, and the tracker read the number rather than the intent — so
  every day after a picture ends was told to stay dark, when it is nobody's
  business. The advice for the two is opposite: one must be left alone or the
  drawing is damaged, the other is free.

  Only the human `--track` report was affected. The JSON and Markdown formats
  carry `today.kind`, which named the two apart correctly all along.

  The test written for this passed against the bug first time round: a day
  outside the picture with *no* contributions is not recorded at all, so it
  takes a different path and never reaches the branch. It needs a day that is
  both outside the picture and already contributed to, which is exactly the
  case that produced the report.

## [0.6.0] - 2026-08-23

### Added

Pixel art across the whole year. The font draws five rows of two shades on
Mon–Fri; a **canvas** is the general case — seven rows, up to 53 columns, any
of GitHub's five shades on any day, the weekend included.

- **`--template NAME` and `--list-templates`.** A catalogue of whole-year
  pictures, shipped with the crate. `--list-templates` prints each one with a
  thumbnail, because a name and a sentence are not a picture and the point of
  choosing one is what it looks like. Contributing a template is dropping a
  `.art` file into `art/templates/` — `build.rs` embeds every file it finds, so
  there is no list to remember to edit. Local templates in `./templates/` and
  `~/.config/mossaic/templates/` shadow the built-in ones, so a template can be
  tested under the name it will eventually ship with.
- **`--matrix FILE`.** Draw a `.art` file: seven rows of `0`–`4`, or of the
  blocks ` ░▒▓█`, with `#` comments and a `# name:` / `# author:` /
  `# description:` header. A short row is padded with dark days, so an editor
  that strips trailing whitespace cannot corrupt a picture whose last column is
  dark.
- **`--draw`, an editor for the year itself.** Arrows or `hjkl` to move, `0`–`4`
  to paint, space to cycle a cell, the mouse to paint directly, `c` clear, `i`
  invert, `u` or `ctrl-z` undo, `s` save. The HUD shows the date under the
  cursor, the days at each shade, how well those shades will separate for a
  reader on any palette GitHub ships, and **what the picture would cost in
  commits** — the same arithmetic `--write` uses rather than an approximation
  of it. Days in the partial weeks at either end of the year are drawn as `·`
  and cost nothing, because they are not days the year has.
- **`--image FILE`, with `--invert` and `--dither`.** A PNG becomes a year:
  shrunk to the calendar keeping its aspect ratio, and quantised to five
  shades. A dark pixel becomes a busy day, the way ink reads on paper. Every
  source pixel that lands in a cell is averaged into it — the shrink is
  enormous, and sampling one pixel in twenty throws the picture away.
  `--dither` is Floyd–Steinberg, so a gradient reads as one rather than as four
  bands. The decoder is written here rather than pulled in: zlib is already
  present for the kitty protocol, so this costs no new dependency. PNG only,
  and it says so — a JPEG is named as a JPEG, with the one command that
  converts it.
- **`art::Canvas`**, `art::band`, and **`plan::Plan::from_levels`** — the
  library half. A canvas tracks, saves, backfills and writes exactly as text
  does, and the GitHub Action reads the same JSON, because `Day` was already a
  *band* rather than a target and a level-2 day is that band with different
  numbers.

- **`art::Canvas::closest_pair`**, and the palette rule it exists to enforce.
  GitHub's five greens are not evenly spaced: every *adjacent* pair is 9–20 ΔE
  apart in the worst palette it ships. `{0, 2, 4}` is the only three-shade set
  with no faint pair in it, and there is no clear set of four — proved by
  enumeration in the suite rather than asserted in prose.
- **The GitHub Action takes `template`, `matrix`, `image`, `invert` and
  `dither`.** Exactly one of `text`, `template`, `matrix` or `image` says what
  is being drawn, and giving two is refused rather than guessed at. Every
  existing input and all twenty outputs are unchanged and work for a picture:
  a picture is the same plan underneath. `matrix` and `image` are paths in your
  repository, so a workflow without `actions/checkout` is told that rather than
  told the file is missing.

### Changed

- **Contrast is reported for the shades that look most alike**, not the
  darkest and brightest. The widest pair always flatters: a picture spanning
  levels 0 to 4 reads as ΔE 70 and can still hold two greens nobody can
  separate, because the ones sitting next to each other are 9 apart. This
  changes what `--template`, `--matrix`, `--image` and `--draw` print; a text
  plan is unaffected, since two shades have only one pair.
- **The reference template is drawn in three shades, not five.** `dragon.art`
  used all five to demonstrate the format, which demonstrated the wrong thing:
  the rendered chart is what showed it up. It reads clearly now.
- **`--top` and `--background` are refused with a picture** rather than
  silently ignored. They place letters on rows and shade the field behind
  them; a picture uses the whole week and names its own shade for every day.
  Only when typed, so the defaults nobody chose still work.
- **`plan::Plan::holes` counts any day past its ceiling**, not only the ones
  inside the text's own block. A canvas has middle shades, and a level-2 day
  that has crept to level 4 is damage nothing takes back. This cannot change
  what a text plan reports: text gives a letter day no ceiling — brighter than
  brightest is still brightest — so there is nothing for one to pass.
- **`plan::Spec` carries an optional `art` field**, the picture stored inline.
  A name would be a pointer to something that can change underneath a plan, and
  every other field here is resolved for exactly that reason. Plans written
  before this load unchanged, and a text plan is written byte-for-byte as it
  was — the field is skipped when absent.

  **One direction does not work, and cannot be made to.** A plan saved from a
  *picture* and then read by 0.5.0 or earlier draws the picture's **name** as
  text, because that version has no idea the `art` field exists and serde
  ignores what it does not know. Nothing added here can change what an already
  released binary does with a file. If you keep a canvas plan, keep a mossaic
  that understands it.


## [0.5.0] - 2026-08-21

### Added

- **Shapes in the font — `mossaic-art "I :heart: RUST"`.** Nineteen of them:
  `:star:` `:heart:` `:smile:` `:sad:` `:check:` `:circle:` `:square:`
  `:triangle:` `:diamond:` `:note:` `:sun:` `:moon:` `:bolt:` `:up:` `:down:`
  `:left:` `:right:` `:skull:` `:flower:`, several with aliases (`:cry:` is
  `:sad:`, `:zap:` is `:bolt:`). A shape is written between colons so it can be
  typed on any keyboard; the symbol works where you can type one, and so does a
  pasted emoji — ⭐ draws `:star:`, 😢 draws `:cry:`, and the variation selector
  an emoji keyboard adds is dropped rather than refused. All three spellings
  become the same character before anything else sees them, which is what lets
  a shape survive being written to a plan, uppercased, and read back by
  `--track` every morning — including into the commit message `--write` leaves
  behind.
- **Punctuation**: `!` `?` `,` `'` `"` `+` `=` `<` `>` `(` `)` `/` `\` `*` `_`
  `@` `&` `#` `%`. The font is 77 glyphs where it was 39.
- **[A picture of everything the font can draw](README.md#what-you-can-draw)**,
  in the README and in `docs/ART.md` — every glyph rendered as contribution
  cells by the same rasteriser that draws the chart, in real Primer greens on a
  level-1 field. An image rather than a table of characters for the same reason
  the sextant chart is gone: half of these symbols are ones a browser may have
  no font for, and a picture of the cells has nothing to be missing.
- **`mossaic-art --font --png PATH`**, which writes that sheet. The terminal
  view is still `--font` on its own.
- **`graphics::sheet`**, the rasteriser generalised from a calendar's seven
  rows to any rectangle — so the sheet is drawn by the code that draws the
  chart rather than by a second one that would drift from it. `graphics::grid`
  is now a call to it and draws identical pixels.
- **A list of everything the font can draw** in the README as text as well, and
  tests that check both against the font: every symbol and emoji in the table,
  and the image itself, regenerated and compared byte for byte. A table of
  glyphs is exactly the documentation that rots, and it is the only place most
  people will look.

### Changed

- **`:` is the shape delimiter and has no glyph of its own**, which is what
  keeps the grammar to one reading. A name nobody has drawn, or a colon that
  closes nothing, is refused with the list of shapes rather than guessed at.
- **`mossaic-art --font` names its shapes** (`:star:`) instead of printing the
  symbol. Several of them are ambiguous-width, so a terminal may draw one in
  two columns and tear the aligned output apart.
- **The README no longer prints the sextant chart inline.** It was 740
  block-sextant characters (`U+1FB2B`, `U+1FB1B`, Unicode 13) that too few
  systems have a font for: where one is missing the browser substitutes a font
  of a different width and shears every row of a 176-column chart apart, which
  is a worse advertisement for the fallback than no picture at all. The promise
  it was making stays, with the one command that shows it in a terminal, where
  the characters are guaranteed to work.

### Tests

- **The pixel path is asserted as a picture, not as a byte count.** termlens
  0.6 hands back the payloads an application transmitted and decodes them, so
  `tests/pixels.rs` now checks what the chart actually drew: that the year is
  pinned to the 106x7 character cells the layout reserved and placed on the
  grid's own origin, that it goes out as *one* image however many of kitty's
  4096-byte chunks it takes, that one moved cursor sends a single day-sized
  image rather than a cheap-looking year, and that the chart deletes its
  images before it exits instead of leaving them over whatever comes next.
  None of that changes a cell on screen, which is why none of it was
  assertable before.
- **The year drawn is checked against the year described.** Every day's centre
  pixel is read out of the decoded image and counted: the number drawn in
  Primer's brightest green has to equal the number the footer calls active.
  The two halves of the chart — the picture and the text under it — had never
  been compared to each other, and nothing on screen can compare them.
- **The in-process sixel decoder rounds the way a terminal does.** It
  converted a percentage back with `p * 255 / 100`, the exact inverse of the
  encoder's own rounding, so a systematic disagreement with real terminals
  would have round-tripped perfectly through a test whose stated purpose was
  to catch exactly that.

### Changed

- **`Esc` no longer quits the chart.** It cancels the username prompt and
  dismisses the help overlay, which is all the UI ever implied it did, and `q`
  is the only quit key. 0.4.0 took the other half of #34's suggestion and
  documented `Esc` instead, which left the complaint the issue opens with
  untouched: pressing `Esc` to dismiss a tooltip exited the program. Documenting
  a surprise is not the same as removing it. (#34, #44)

## [0.4.0] - 2026-08-20

### Added

- **`--today DATE` on the chart, not just the tracker.** 0.3.0 made time an input
  for `mossaic-art` and left `mossaic` reading the clock, so the two disagreed
  about whether time is an input at all — and the still-to-come half of the
  rendering was reachable only from a live fetch, which is why the cursor could
  vanish there unnoticed. With `--file` it also makes a saved year show its future
  days, which is what a plan snapshot for next year actually is. (#38)
- **`--palette auto` can pick winter.** `Season::on` matched only Halloween, so a
  scale that is fully implemented in all three appearances, measured among the nine
  palettes `Shades::worst` reads, and askable with `--palette winter` could never
  appear by itself. GitHub does not publish the windows; December 19–25 is what it
  has been observed using, and the code says so rather than claiming a
  specification. (#22)
- **The chart says when a protocol was asked for and could not be used.**
  `--graphics kitty` without a cell size drew characters silently; `--capabilities`
  explained it and the chart did not. (#37)

### Changed

- **Cells are the size github.com draws them.** The 5% border was drawn first and
  the fill inset by it, so the coloured square measured 14px in a 20px pitch —
  0.700, where github.com's is 11 on 14, or 0.786. Every cell was about a ninth too
  small with a dark rim where a hairline belonged, `--png` included, which is where
  the README's own screenshots come from. The square is now drawn at full size with
  the hairline over its edge, and the offsets are rounded to whole pixels: at a 9x19
  cell the opaque extent was 12x11 where 12x12 was drawn, soft on one axis and crisp
  on the other. (#20)
- **A current streak is the run ending on a given day**, so `Calendar::stats` takes
  one. Both loops compared positions in a list rather than dates, so any gap read as
  an unbroken run — ten non-adjacent Mondays reported a ten-day streak — and the
  "quiet today" tolerance was applied to the last elapsed day of *any* year, so a
  year that ended a decade ago reported a current streak of forty. (#18)
- **`mossaic-glyphs` uses the shared argument parser**, so all three binaries agree
  about what a user notices: `--color=never` is honoured rather than ignored, an
  unknown option or a stray argument exits 2 with a message naming the binary, and a
  missing value says so instead of quietly defaulting. (#25)
- **`Rgb::luminance` is now `Rgb::brightness`.** It applies the luminance
  coefficients to gamma-encoded sRGB with no linearisation, so it was not the
  quantity its name promised — mid grey came out 0.502 where relative luminance is
  0.216. The threshold it produces is the more useful one for choosing a terminal
  theme; only the name was wrong. (#35)
- **A flag that would do nothing is refused rather than ignored.** `--track` with
  `--snapshot`, `--write` or `--repo` wrote nothing and said nothing; `--demo` with
  `--file` silently picked the demo. Distinct from `--commits`, which tracking has no
  use for but which is a tuning parameter rather than a side effect somebody asked
  for. (#26)
- **The legend says `auto:` while the chart is choosing.** Cycling with `d` past the
  narrowest style lands back on `Auto`, which resolves to whatever fits — so the
  press looked like it had done nothing. (#34)

### Fixed

- **Pixel images are bounded by columns as well as rows.** Sixel clears the
  character cells it is about to cover by writing spaces, and did so with no idea
  how wide the terminal was: a 53-week grid wrote 106 of them from column 6, so on
  an 80-column terminal seven rows wrapped over the weekday gutter, the right border
  and the rows below — and stayed wrapped, because ratatui believed it had written
  those cells. The legend image was never bounded at all, and was clamped onto the
  frame's last row. (#17)
- **A shade GitHub names and this version does not is derived, not dropped.**
  `level_of` mapped anything unrecognised to 0, and nothing downstream re-derives
  one — so a day with forty contributions was painted exactly like an empty one
  while the header reported a full year. The fallback is `art::level`, GitHub's own
  rule, which the art costing already used. (#19)
- **The keyboard cursor is visible on a day that has not happened.** `patch` drew
  nothing at all without a level, the ring included, and `filled_rows` blanked a
  future day before consulting the mark — so it vanished in pixel, rounded, snug and
  squares cells while the five bordered styles showed it, and the detail line went on
  naming the day it was on. (#21)
- **The capability probe reads a reply that shares its buffer.** Only the first
  `CSI ?` was tried, so a `CSI ?2026;2$y` — the DECRQM answer for synchronized
  update, the mode this program itself uses — left in the tty queue by whatever ran
  before us hid sixel *and* the sentinel, making every start-up pay the whole 250 ms
  deadline. `OSC 11` now also accepts the `#rrggbb` form of an X colour spec, which
  was read as no answer at all, so a light terminal replying that way got the dark
  palette. (#23)
- **`[` and `]` stay inside the years `--year` accepts.** The fallback for a year
  outside the contribution set stepped without a bound, one `gh` subprocess per
  keypress, and the header named years the CLI refuses to be given. (#24)
- **At 80x24 the chart still says how to get out.** The footer was one 111-character
  line, hard-truncated, so neither `q quit` nor `? help` was on screen; the note row
  was not counted in the chrome budget, so at one particular height it evicted the
  footer; and the help overlay truncated from the bottom, dropping what the terminal
  can draw and `any key closes this` with it. The footer now drops the guessable
  hints first and the overlay drops its cheapest lines. (#27)
- **A click that misses a day puts the tooltip away**, instead of leaving it naming
  an unrelated date — which on a terminal that reports clicks but not motion nothing
  later corrected. And the mouse no longer acts behind the help overlay, where the
  wheel changed year and started a fetch for a year the reader could not see. (#28)
- **`--png` refuses an empty year** rather than writing a zero-width PNG, which the
  format forbids and no viewer opens, and reporting success. (#29)
- **The help overlay is opaque on kitty.** An image at `z=-2` draws over a cell
  background rather than under it, and the panel sets one, so the chart showed
  through its text. The painter now stands down while it is up. (#30)
- **The advice line never points at a smaller style that does not exist.** From
  `Auto` at its narrowest it said "press d for a smaller style", where `d` goes to
  pixels — three times wider. It now names the columns a year needs. (#31)
- **`--capabilities` honours `--cell`**, so the one command whose job is explaining
  the pixel decision no longer reports the opposite of what the run would do. (#34)
- **A calendar naming a day twice is refused** rather than keeping whichever record
  an unstable sort put last, and a GraphQL error without a `message` surfaces as an
  error rather than as "unexpected response from gh: missing field `message`".
  `calendar::demo` no longer panics on a year no calendar can hold. (#35)
- **The character cell is measured again on a resize**, which is also when a font
  size changes — `docs/DESIGN.md` promises the geometry is scaled to whatever a cell
  measures, and it was measured once at startup. (#37)
- **Eight measured claims in the design notes, and five in the source.** The
  tightest adjacent ΔE is 9.1 (light + halloween, levels 1 and 2), not the 10.8 that
  five places quoted for a different pair (`src/art.rs` among them); the sixel coarsening never triggers for a
  chart, which needs 20–27 of 256 registers; the kitty layering is two layers at
  `z=-2` and `z=-1`, not one at `z=-1`; the probe asks five questions, not four, and
  has a window-size fallback; the two-level gap is warned about rather than enforced;
  the byte figures are ~5 KB and 44 KB at a 9x19 cell; the xterm-256 collision is
  between levels 0 and 1 rather than 1 and 2, and the dimmed ramp ties rather than
  inverts; and the layers block was missing four modules. The load-bearing claim —
  two levels apart never below ΔE 35.4 — holds, and is now pinned by a test. (#33)
- **Release hygiene.** `.claude/` no longer ships inside the crate,
  `extract-changelog.sh` runs from anywhere rather than only the repository root, and
  `docs/RELEASING.md` gained the two steps whose absence let three `action@v0.2.0`
  references go stale: bumping them, and repointing the changelog's own link
  definitions. (#32)

### Documented

- **The advice line named a window size that would not have worked.** It quoted the
  drawable area inside mossaic's own border, so a reader with a 17-row window was
  told it "has 15" — resizing to the 17 it asked for still did not fit. Both numbers
  are now the ones a terminal reports. The README's figures were wrong in the other
  direction ("about 115×26" for the bordered grid, against 166×27), and are now
  measured in a pty: 112×19 for pixel or square cells, 165 columns for rounded
  corners. (#31, #33)
- **The README is a quarter shorter and both its pictures are 2027.** The headline
  claim is *"2027 should read VYNCINT"* and the screenshot was a 2026 calendar, so
  the first thing a reader saw disagreed with the first thing they read. Both
  images are now the same planned 2027 year — once in pixels, once in sextants —
  and the screenshot draws the letters on a **level-1 field** rather than on an
  empty graph, which is the option the guide recommends and the old picture never
  showed. Its caption is the two commands that reproduce it byte for byte.
  It was also rendered with the pre-#20 geometry, so the one image whose entire
  job is showing that mossaic draws github.com's cell size was showing cells a
  ninth too small; and the terminal mock was several versions stale — no `? help`
  in the footer, no streak in the summary, no `auto:` on the legend, and an
  active-day count from before `--today`. Both are regenerated from the binary.
  The file-layout and test-layer sections, which duplicated `CONTRIBUTING.md`,
  are now links to it. (#20, #33)
- **Every byte figure in `docs/DESIGN.md` §4 is now the measured one**, and the
  three places that quoted it agree: 4.9 KB on the wire for a year over kitty
  against 38 KB of sixel, and 243 against 591 bytes for a cursor move. The table
  said 5 KB/44 KB, §13 said 43 KB, and the tests' own comments said 8 KB/45 KB.
  `tests/pixels.rs` prints what it measured, so the next reader does not have to
  guess which was right. (#33)
- **§3 says how the border is drawn**, which is the whole of #20: over the square's
  edge, not inset into it, with the offset rounded to whole pixels. (#20, #33)
- **Which palette the legibility numbers describe.** `Palette::separation` measures
  the 24-bit values whatever the terminal can show, and art is read in a browser, so
  those are the right numbers for the decision — but `docs/ART.md` now says so
  rather than leaving a reader on a 256-colour terminal to assume the figures
  describe what is in front of them. (#36)
- `Esc` quits, which nothing said. (#34)

## [0.3.1] - 2026-08-20

### Added

- **`tests/pixels.rs`: the pixel path, end to end.** Eight tests over the half of
  the program that was not merely unasserted but *unreachable*. mossaic decides
  whether to draw pixels by asking the terminal, so a harness that answered no to
  every question could only be driven down the text path — the suite worked around
  that with `--graphics sixel --cell 10x20`, which forces the protocol and hands
  over the cell size, skipping the probe, the fallbacks and the auto choice.
  termlens 0.5 states which terminal is being simulated, so the real decision runs.

  What that buys, beyond the probe itself: the byte budgets in `docs/DESIGN.md` §4
  are now checked against the wire (a year is ~5 KB over kitty against ~44 KB of
  sixel, and the test holds the order of magnitude the design decision rests on);
  the diffing in §5 is checked the same way, since one cursor move costs under a
  tenth of a year rather than re-sending it; the cell contract in §3 is asserted
  through a terminal for the first time, with all seven grid rows left to the
  painter while the month labels stay text; `--graphics text` is checked to send no
  image at all on a terminal that could draw one; `Auto` is checked never to place
  an image too wide to fit; and `--capabilities`, which had no test at all because
  no harness could answer the questions it asks, is checked to agree with what the
  chart then does.
- **Two tests for behaviour no content assertion can see.** An idle chart repaints
  on an 80 ms timer so the loading spinner can turn, and every one of those frames
  shows exactly the right content — `printable_chars` is what shows that a settled
  chart writes nothing at all. And mossaic ignores keys it does not bind silently,
  which used to be the same screen as refusing them with a bell; `bells()` tells
  the two apart.

### Changed

- **termlens 0.4.2 → 0.5.0** (dev-dependency). `send`, `send_str` and `paste`
  return `Result` rather than panicking, so every input call in the suite now
  propagates with `?` — 24 call sites, which is the whole migration.

## [0.3.0] - 2026-08-19

### Added

- **`--today DATE` makes "today" an input.** The tracker read the clock, so its
  answer to "what does today owe" was a fact about when it ran rather than about
  a calendar and a date. Now it can be told, which is what lets a report be
  reproduced, lets a day that has not arrived be asked what it will owe, and
  lets the tests assert on a report at all. (#2, #3)
- **`--backfill` commits what the days already past are short of, and nothing
  else.** A plain `--write` puts the same flat count on every lit day, including
  the ones already bright — and adding to the busiest of those raises the year's
  peak, which is the very thing every letter day is measured against. A shortfall
  cannot do that: `need` is at most the peak already, so what every other day
  owes is unchanged afterwards and one pass of arithmetic is enough. Days still to
  come are deliberately left for an ordinary commit on the day; back-dating is
  only how you reach the ones that have gone. `--today` is what "past" means.
  Needs `--repo`, and `--write` to commit. (#7)
- **`keep-dark`, a day the report now warns about.** A day inside the text block
  that is not part of a letter has to stay empty, and a contribution on it is
  the one loss nothing takes back. The Action gains `today-kind` and
  `tomorrow-kind` outputs, so *do not commit tomorrow* can arrive a day early.
  (#4)
- **A Windows job in CI.** The `cfg(not(unix))` probe was never compiled by any
  gate, and had drifted out of date in two ways that `-D warnings` would have
  caught. (#11)

### Changed

- **`fail-on: behind` counts letter days only.** It tested `today.short`, which
  is also non-zero for a short *background* day — so with `background` set, each
  of the year's ~290 field days failed the job, blaming a letter day for it.
  (#9)
- **A report says nothing about a day its own year does not hold.** Tracking
  2024 while it is 2026 reported on a day in 2026 and called it `outside`, which
  is true of the wrong calendar; `today` and `tomorrow` are now `null` there.
  (#4)
- **`hole` names damage rather than position**, in the JSON report and in the
  markdown one. A clean day inside the letters is `keep-dark`; `hole` is what it
  becomes once it is too bright. The old value was a *position*, and the markdown
  report read it as damage — so with a background drawn, a day inside the letters
  holding **no contributions at all** was reported as "inside the letters and
  already lit — a permanent hole". It now reads as the background day it is.
  (#4)
- **A failed fetch names whose year it was reading.** Whose contributions to
  track can come from a saved plan, and "gh was not found" gave no hint which
  login it had resolved. The login is stripped of control characters where it is
  resolved rather than at each of the places that print it, which is the rule the
  calendar already followed — a plan file is a file someone may have sent you.

### Fixed

- **A calendar has to sit somewhere a calendar can sit.** `github::parse` bounded
  how *wide* a saved calendar was (400 days) but not where it *was*, and the grid
  reaches outside the days it is handed: back to the Sunday before the first, and
  a week forward from the cursor. A file whose first day was within three of the
  earliest date a `NaiveDate` can express panicked in release as well as debug —
  and in the chart that was the worst of it, because the fetch runs on its own
  thread: the thread died and the screen sat on "loading" for ever, with no error
  and no way to retry. `Calendar::build` degrades to an empty grid rather than
  panicking, for the same reason `art::Grid::new` returns `None`.
- **The cursor cannot be walked off the end of the calendar.** `move_cursor`
  added to the date and clamped afterwards, so the clamp could not save it: with
  a calendar ending within a week of the last representable date, one arrow key
  ended the process.
- **A saved plan is validated when it is read.** `--plan PATH` names a file, and
  a file need not have come from your own `--save` — so it was the way around
  every bound the command line enforces. A `top` of `usize::MAX` wrapped past
  `place`'s guard (`usize::MAX + 5` is 4, which is comfortably "inside" a
  seven-row week) and drew the letters on scrambled rows; a `commits` of
  `u32::MAX` quoted four billion commits a day; a `year` of -262143 panicked
  building the calendar, and one of 180000 drew a calendar `cli::YEARS` exists to
  refuse. `Spec::validate` applies the flags' own ranges, so a saved plan can
  never mean something a typed command could not.
- **`art::Grid::new` keeps the promise in its own doc comment.** It said it
  returned `None` rather than panicking "because this is a library: a year
  arriving from a command line, a file or a caller is input" — and then stepped
  back to a Sunday with unchecked arithmetic, which panics in the first week a
  calendar can express. Two guards for one hole, because the second is what the
  library owes a caller that is not this CLI.
- **Three counts from a `--merge` calendar no longer wrap.** The year's peak — the
  number the entire costing model rests on — was accumulated with `+=`. A
  calendar whose busiest day held four billion reported a peak of 8 and quoted a
  price to match it, in release builds; in debug it panicked. Everything around
  them already saturated or widened.
- **Numeric options are bounded where they are read.** `--year` was
  range-checked because a binary once passed 999999 through to a panic; every
  other number took the unguarded path, and `as` is not a check. `--commits -1`
  came out as 4,294,967,295 — which `--write` would then try to build a
  fast-import stream for — `--commits 0` drew bright letters for no commits at
  all, `--top -1` wrapped past the guard meant to catch it, and
  `--start-week -1` reached `usize::MAX`, where building a date from it panicked.
  A start column too far right is now refused with the last one that would have
  fitted, rather than silently drawing a plan of no days. (#5)
- **A saved plan's `user` is no longer discarded.** It was read out of the file
  and then overwritten with the nothing a bare `--track` carries, so
  `mossaic-art --track` ignored the login the plan named — and with `gh`
  authenticated it tracked the wrong person rather than saying so. (#6)
- **A `--merge` calendar from another year says so.** Every day of a 2026
  calendar falls outside a 2027 grid, so it filtered down to nothing and
  everything downstream was correct about an empty year: 9,527 contributions
  read as none, and a plan that cannot be drawn read as reachable at one commit
  a day. (#8)
- **`--today` outside the plan's year says so.** The flag carries no year of its
  own, so `--today 2027-06-01` against a plan whose year defaulted to this one
  asked about a calendar the plan does not cover — and the entire "what to do
  next" half of the report silently vanished. Still allowed, because every letter
  day of an ended year is overdue and that is a retrospective worth asking for.
- **Test scratch files no longer share a fixed path.** Fourteen of them named a
  constant under the temp directory, so two test processes in one checkout — a
  stress loop beside an ordinary `cargo test` — raced and failed in ways that
  looked like the code. `CONTRIBUTING.md` §3 asks for hermetic tests, and a fixed
  global path is not one.
- **Two tests no longer assert on the wall clock.** One claimed whatever day it
  ran on was a lit day inside the letters — true when it was written, false the
  morning after — and another that 2027 had not started. Both now pin `--today`,
  and CI runs the CLI suite a second time from a timezone that is already
  tomorrow. (#3)
- **The command `--track` suggests for back-dating now does what the sentence
  above it promises.** It printed a plain `--write` with the text typed out,
  which ignored the saved plan, defaulted to 4 commits a day where the plan
  needed 110, and wrote to every lit day rather than the short ones. (#7)
- **Sixel uses all 256 colour registers.** The capacity check bailed at a full
  palette rather than a full-plus-one, and it ran after an index had been handed
  out — one step later and `seen.len() as u8` would have wrapped to 0 and
  aliased a colour. Restructured so no such index is ever constructed. (#14)
- **Rustdoc**: `term::probe` carried doc comments on both sides of its
  `#[cfg]` and rendered them concatenated; `calendar::demo`'s summary line
  belonged to `Stats`; the non-unix `probe` had no documentation at all. (#10)
- **`calendar::demo` no longer re-implements GitHub's shading.** It called
  `art::level`'s formula a second time, in `u32` where the original widens to
  `u64` — a second place to change when GitHub restyles the graph, in a crate
  whose whole point is agreeing with github.com. (#14)

### Removed

- **`y` and `Y` no longer change year.** They were undocumented, they duplicated
  `[`, `]`, `PageUp` and `PageDown`, and in a chart that binds `h j k l` a `y`
  that silently moves the year is the one binding with a real chance of
  surprising a vim-handed user, to whom it means *yank*. `PageUp` and `PageDown`
  are documented now, in the README and in the `?` overlay. (#12)

## [0.2.0] - 2026-08-19

### Changed

- **The GitHub Action installs the tracker from crates.io** instead of building
  the checked-out repository, and gains a `version` input to say which release:
  the default, `latest`, follows crates.io, and a pinned number changes only
  when you change it. Nothing is cached — a fresh `--locked` install per run
  costs a minute or two and can never be stale, poisoned, or the wrong
  version. The ref you pin (`@v0.2.0`) now chooses only the action's own
  steps.

### Fixed

- **Tracking is no longer refused because of a flag it does not use.** Over a
  busy year, `--track --merge --background 1` failed with "the letters would
  not show" — a check meant for runs that *draw*, where `--commits` is what
  each lit day gets. Tracking never writes a commit; it works out what a
  letter day needs from the year's real peak. The GitHub Action passes no
  `--merge` and so never hit it, which meant the Action and the CLI disagreed
  about the same plan. Found by running the Action against a real year and
  comparing.
- **A hole is called a hole again.** With no background drawn, a lit day inside
  the letters reported as "background — 113 contributions, 113 too many for
  level 0", naming a shade the plan never asked for. The markdown report always
  got this right, so the text report was the one disagreeing with it.

## [0.1.1] - 2026-08-19

No functional changes — the crate is byte-for-byte the same tool as 0.1.0.
This release exists to prove the publishing pipeline works the way it is
supposed to.

### Changed

- **Releases publish through crates.io Trusted Publishing.** The workflow
  exchanges the job's OIDC token for a credential that lives for minutes, so
  no registry token is stored on the repository at all. 0.1.0 could not do
  this — Trusted Publishing is configured *on a crate*, and the crate did not
  exist until 0.1.0 published — so it went out with a stored token, which has
  since been deleted along with the zizmor exception that covered it.

## [0.1.0] - 2026-08-19

First release. The **Changed** and **Fixed** sections below record decisions
taken during development rather than changes against a previous release —
there was none.

### Added

- **The chart.** A whole year of GitHub contributions in the terminal: every
  week drawn, including the days still to come, with a cursor that moves by day
  and by week, year navigation that visits only years with contributions, and
  streak statistics computed over the days that have actually happened.
- **Primer colours**, read out of the stylesheets github.com serves rather than
  transcribed: the light, dark and dark-dimmed scales, plus GitHub's seasonal
  `winter` and `halloween` palettes on the dates GitHub itself shows them.
  Light or dark follows the terminal's own background over `OSC 11`.
- **Pixel cells**, at github.com's geometry — an 11px square on a 14px pitch,
  2px corner radius, half a pixel of border — anti-aliased from a signed
  distance field and square whatever the font's aspect ratio. Sent over the
  **kitty graphics protocol** (RGBA, zlib'd: 507 KB of image becomes 8 KB on
  the wire) or **sixel** (palette, run-length encoded), with block sextants as
  the fallback where the terminal draws neither.
- **A capability probe** that asks the terminal instead of sniffing `TERM`:
  the kitty graphics query, `OSC 11`, `CSI 16 t`/`CSI 14 t` and device
  attributes in one round trip, read from `/dev/tty` with `O_NONBLOCK` so a
  terminal that never answers costs a timeout and nothing else.
  `--capabilities` prints what yours said.
- **Mouse hover**, with github.com's own tooltip wording (`97 contributions on
  August 19th.`) floating above the grid. Motion, drag and click all hover,
  because `1003` motion reporting is the mode most likely to be missing; the
  wheel changes year; `m` hands mouse reporting back to the terminal. A hovered
  day repaints one cell, not the year.
- **`--png`**, which writes the chart as an image using the same rasteriser the
  protocols feed from — the chart, from a terminal that draws no pixels.
- **`--cell WxH`**, for terminals that will not report their cell size.
- **`mossaic-art`**, a binary that writes text into a contribution graph by dating
  commits: a 5×5 font, placement on Mon–Fri, a preview, snapshots the chart can
  render, and `git fast-import` for the tens of thousands of commits an active
  year can cost. It never pushes.
- **`mossaic-glyphs`**, which shows the fallback cells so a terminal's rendering of
  block sextants can be checked at a glance.
- **Synchronized frame updates** (DEC 2026) around every repaint, so a terminal
  that understands them shows a frame's text and images together.
- **`--demo`**, a deterministic sample year that needs no account, no `gh` and
  no network — so the chart can be seen before anything is authenticated.
- **`?` in the chart**: an overlay with the keys, the mouse, and what this
  terminal can actually draw. The question "does my terminal do pixels?" is
  answerable without leaving the chart or knowing that `--capabilities` exists.
- **`-V` / `--version`**, and a `--help` organised around what people come to
  do rather than around the list of switches.
- **`mossaic-art --track`**, which compares the plan with what has actually been
  contributed: how many letter days are bright, what today and tomorrow owe, how
  much is left, and — the part no amount of committing fixes — how many days
  inside the letters are already lit and never can be unlit. It sweeps
  `--start-week` to suggest the placement that runs into fewest of them, and
  draws the year with each day coloured by what the plan makes of it.
- **A GitHub Action** (`vyncint/mossaic/action`), so a plan can be tracked on
  a schedule instead of by remembering to ask. It runs the tracker, writes the
  report to the job summary, and hands back `verdict`, `headline`, `markdown`,
  `json` and the scalars — `bright`, `owing-commits`, `holes`, `today-short`,
  `tomorrow-need`. `fail-on: behind` turns "today owes something" into a failed
  job. Sending the report to Slack, Discord, email or an issue is a step you add
  after it; `action/README.md` carries one for each and a repository setup guide,
  and `action/track.example.yml` is the file to copy.
- **`mossaic-art --track --format json|markdown`**, which is what the Action reads: every
  number the text report prints, in a shape a machine and a message can carry.
- **`mossaic-art --font`**, which prints every glyph side by side — the view a new one
  has to be judged in, for whoever writes it and whoever reviews it.

- **A commit policy, enforced.** AI assistance is welcome; AI attribution is
  not. `commit-policy.yml` runs `check-no-ai-attribution.sh` over every commit
  in a pull request and rejects `Co-Authored-By` trailers naming an assistant,
  "Generated with" watermarks, and bot identities. The check is shared verbatim
  with [termlens], which runs the same rule — two repositories enforcing one
  policy should not drift.

### Changed

- **`mossaic-art --background LEVEL`**, which draws the background as a shade
  instead of leaving it empty. Contribution art used to cost you the rest of
  the year — keeping the letters visible meant *not contributing* on the other
  290 days. Now the letters are one green against another and every day stays
  green. Because GitHub's five shades are not evenly spaced, the two you pick
  are measured in CIELAB across all nine palettes GitHub ships and reported as
  `ΔE 35 at worst, clear`: adjacent levels fall as low as ΔE 10.8, levels two
  apart never below 35.4, so the tool asks for a gap of two and says so when it
  does not get one. A background day is tracked as a band — a floor to reach
  and a ceiling to stay under — and the Action gains `background`, `legibility`,
  `separation` and the `field-*` counts.
- **The extra binaries are namespaced**: `art` and `glyphs` are now
  `mossaic-art` and `mossaic-glyphs`. Both were about to go onto everyone's
  `PATH` under names nobody could guess belonged to this, and `art` in
  particular is a name someone else's tool is entitled to.
- **A plan can be saved**, so tracking needs no flags at all:
  `mossaic-art VYNCINT --year 2027 --save` writes `mossaic-plan.json`, and
  `mossaic-art --track` reads it. The placement is stored *resolved*, which
  closes the one trap in the tracker — comparing against a different plan
  because a flag was typed differently. Typed flags still win over saved ones.
- **`--color auto|always|never` on the text tools**, honouring
  [`NO_COLOR`](https://no-color.org); `--no-colour` is now a spelling of
  `--color never`. `-V`/`--version` and `-y`/`--year` work everywhere they read
  as though they should.
- **One argument parser** behind all three binaries, so they agree about the
  things a user notices: `--year=2027` and `--year 2027`, what a missing value
  says, and that every error is `binary: message` with exit code 2.
- **The README leads with a quickstart** rather than with prerequisites, and the
  contribution-art material moved to `docs/ART.md` — a front page and a manual
  are different documents.

### Fixed

- **A contributed glyph can no longer break the build's silence.** A row a
  character short used to index past the end and panic for whoever drew it
  first; a stray character silently rendered as a dark day. Both are now
  compile-time failures naming the rule they broke, alongside the same for a
  character listed twice. Two further rules — a glyph must draw something and
  not everything, and no two characters may draw the same pixels — are covered
  by tests, because a compiler cannot judge them.
- **Five findings from a security review of untrusted input**, each with a
  regression test: escape sequences from a crafted calendar reaching the
  terminal through the non-renderer output paths; a calendar spanning millennia
  allocating gigabytes; counts from a file overflowing the shading arithmetic;
  a character-cell size sizing an image allocation unchecked; and a git identity
  going into a `fast-import` stream unvalidated. See SECURITY.md for what each
  one was.

- **`--font` and `--capabilities` no longer ignore the flags written after
  them**: both act once the whole command line is parsed.
- **`--help` now lists every spelling the parser accepts.** The test that keeps
  help and parser in step read only the first flag of each match arm, so an arm
  like `"-h" | "--help"` was half-checked — `--help`, `--colour` and
  `--no-color` all worked and none of them were documented.
- **`mossaic-art --year 999999` panicked**, and `--year -5` drew a calendar
  for the year minus five. Both binaries now check the year against the same
  range, and `art::Grid::new` returns `None` for a year no calendar can hold
  rather than ending in an `expect` — it is a library, and a year is input.
- **One cost model, not two.** `commits_for_level` took a day's shade from the
  commits *added* to it but the year's peak from the day's *total* — the same
  day counted two ways, which under-priced art landing on days that already had
  contributions. Shade and peak now both come from the total, the answer is a
  fixed point rather than a 20,000-step search, and `commits_to_reach` states
  the arithmetic in one line that every quoted price goes through. The README's
  worked example (a peak of 112 costing 85 a day) is unchanged; its sweep figure
  moved, and has been re-measured.

[termlens]: https://github.com/vyncint/termlens

[Unreleased]: https://github.com/vyncint/mossaic/compare/v0.9.1...HEAD
[0.9.1]: https://github.com/vyncint/mossaic/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/vyncint/mossaic/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/vyncint/mossaic/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/vyncint/mossaic/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/vyncint/mossaic/compare/v0.6.3...v0.7.0
[0.6.3]: https://github.com/vyncint/mossaic/compare/v0.6.2...v0.6.3
[0.6.2]: https://github.com/vyncint/mossaic/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/vyncint/mossaic/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/vyncint/mossaic/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/vyncint/mossaic/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/vyncint/mossaic/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/vyncint/mossaic/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/vyncint/mossaic/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/vyncint/mossaic/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/vyncint/mossaic/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/vyncint/mossaic/releases/tag/v0.1.0
[GHSA-jp9f-97rv-j4hx]: https://github.com/vyncint/mossaic/security/advisories/GHSA-jp9f-97rv-j4hx
