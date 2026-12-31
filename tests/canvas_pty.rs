//! The pixel-art surfaces, in a real pseudo-terminal.
//!
//! `tests/art_cli.rs` drives `mossaic-art` the way a shell does, which is right
//! for a command that prints and exits. Three of the new ones are not that:
//! `--list-templates` and `--template` paint colour that a pipe never sees, and
//! `--draw` is an event loop with no output at all until something is typed at
//! it. [`termlens`] spawns the real binary under a pty and hands back the
//! rendered screen, which is the only place those claims can be checked.
//!
//! The editor's *logic* is unit-tested in `src/render_tests.rs`, where undo,
//! the cost estimate and the mouse mapping are assertions about state. What is
//! left for here is the half that needs a terminal: that keystrokes reach the
//! model at all, that the screen shows what was drawn, and that quitting puts
//! the terminal back.

use std::time::Duration;

use termlens::{Key, Screen, Terminal};

/// Big enough for 53 columns plus the row-label gutter, and the whole HUD.
const SIZE: (u16, u16) = (100, 30);

fn spawn(args: &[&str]) -> termlens::Result<Terminal> {
    Terminal::builder()
        .size(SIZE.0, SIZE.1)
        .env_clear()
        .env("COLORTERM", "truecolor")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .timeout(Duration::from_secs(20))
        .args(args)
        .spawn(env!("CARGO_BIN_EXE_mossaic-art"))
}

/// A scratch path no other process will touch. The same reasoning as
/// `art_cli.rs`: a fixed global path is shared state between concurrent runs.
fn scratch(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("mossaic-pty-{}-{name}", std::process::id()))
}

/// The editor has painted once its footer is on screen — it is drawn last, so a
/// frame carrying it carries the grid and the HUD above it too.
fn ready(screen: &Screen) -> bool {
    screen.contains("q quit")
}

// ------------------------------------------------------- the catalogue

#[test]
fn list_templates_shows_a_picture_and_not_just_a_name() -> termlens::Result<()> {
    let mut terminal = spawn(&["--list-templates"])?;
    // Waiting for the *process* rather than for a line: this command prints
    // and exits, so a predicate matching part way down its output can be
    // satisfied by a screen the rest of it has not reached yet. Every
    // assertion below is then a race, and it loses on a loaded runner.
    terminal.wait_exit()?;
    // History *and* screen. The catalogue outgrew one screenful when it stopped
    // being a catalogue of one, so the first entry has scrolled off by the time
    // the process exits — and "did this reach the terminal" is the question the
    // test is actually asking, not "is it still visible".
    let text = terminal.screen().full_text();

    assert!(text.contains("dragon"), "the name:\n{text}");
    assert!(text.contains("Dragon"), "the title:\n{text}");
    assert!(text.contains("@vyncint"), "the author:\n{text}");
    assert!(text.contains("53 columns"), "the size:\n{text}");
    assert!(text.contains("built in"), "where it came from:\n{text}");

    // Every template in the catalogue, not just the first: a listing that
    // silently stopped after one would satisfy the assertions above.
    for name in ["dragon", "invader", "moon-watchers", "owl", "pulse", "wave"] {
        assert!(
            text.contains(name),
            "{name} is missing from the catalogue:\n{text}"
        );
    }

    // The thumbnail is the reason to run this rather than read a directory
    // listing, and a name with no picture beside it would satisfy every
    // assertion above.
    let blocks = text
        .lines()
        .filter(|line| line.contains('\u{2588}') || line.contains('\u{2593}'))
        .count();
    assert!(
        blocks >= 5,
        "expected a seven-row thumbnail, found {blocks} rows of blocks:\n{text}"
    );
    Ok(())
}

// ------------------------------------------------------- drawing a template

#[test]
fn a_template_draws_the_year_and_prices_every_level() -> termlens::Result<()> {
    let mut terminal = spawn(&[
        "--template",
        "dragon",
        "--year",
        "2027",
        "--plan",
        "/dev/null",
    ])?;
    // Not `wait_until("commits each")`: that line is the price table's header
    // and the contrast figure is printed after it, so the screen could be read
    // between the two. It flaked on macOS at four threads, which is exactly
    // what the stress workflow is for.
    terminal.wait_exit()?;
    let screen = terminal.screen();

    assert!(screen.contains("Dragon"), "{screen}");
    assert!(screen.contains("2027"), "{screen}");
    assert!(screen.contains("53 of 53 columns"), "{screen}");
    // The months come from the calendar renderer, so their presence says the
    // picture went through the same preview a text plan does.
    assert!(screen.contains("Jan") && screen.contains("Dec"), "{screen}");
    // Every level the dragon uses is priced, and level 0 is named as the one
    // that costs nothing and must stay that way.
    assert!(screen.contains("must stay dark"), "{screen}");
    // Derived from the template rather than hardcoded: which shades it draws
    // in is a design decision that has already changed once, and a test that
    // pins the decision rather than the property fails on the next redraw for
    // no reason at all.
    let dragon = mossaic::templates::find("dragon").expect("dragon");
    for level in dragon
        .canvas
        .palette()
        .into_iter()
        .filter(|level| *level > 0)
    {
        assert!(
            (0..screen.rows()).any(|row| screen
                .row_text(row)
                .trim_start()
                .starts_with(&level.to_string())),
            "level {level} is missing from the price table:\n{screen}"
        );
    }
    // And the honest contrast figure: the closest pair, not the widest.
    assert!(screen.contains("closest pair"), "{screen}");
    Ok(())
}

#[test]
fn an_unknown_template_lists_what_there_was() -> termlens::Result<()> {
    let mut terminal = spawn(&["--template", "wyvern", "--plan", "/dev/null"])?;
    terminal.wait_exit()?;
    let screen = terminal.screen();
    assert!(
        screen.contains("wyvern"),
        "names what was asked for:\n{screen}"
    );
    assert!(screen.contains("dragon"), "and what there is:\n{screen}");
    Ok(())
}

// ------------------------------------------------------- the editor

#[test]
fn the_editor_opens_on_the_year_and_says_which_keys_do_what() -> termlens::Result<()> {
    let mut terminal = spawn(&["--draw", "--year", "2027", "--plan", "/dev/null"])?;
    let screen = terminal.wait_frame(ready)?;

    assert!(screen.contains("untitled"), "{screen}");
    assert!(screen.contains("2027"), "{screen}");
    // The weekday gutter, which is what makes a column a week rather than a
    // number.
    for day in ["Sun", "Wed", "Sat"] {
        assert!(screen.contains(day), "{day} missing:\n{screen}");
    }
    // The HUD's whole reason to exist.
    assert!(screen.contains("commits in total"), "{screen}");
    assert!(screen.contains("level 0"), "{screen}");
    // A blank canvas has one shade, so there is nothing to compare yet — and it
    // says so rather than printing a meaningless contrast figure.
    assert!(screen.contains("one shade only"), "{screen}");
    Ok(())
}

#[test]
fn painting_shows_up_on_screen_and_in_the_numbers() -> termlens::Result<()> {
    let mut terminal = spawn(&["--draw", "--year", "2027", "--plan", "/dev/null"])?;
    terminal.wait_until(ready)?;

    // Four level-4 days, on a row the year definitely holds.
    for _ in 0..10 {
        terminal.send(Key::Char('l'))?;
    }
    for _ in 0..3 {
        terminal.send(Key::Char('j'))?;
    }
    for _ in 0..4 {
        terminal.send(Key::Char('4'))?;
        terminal.send(Key::Char('l'))?;
    }
    let screen = terminal.wait_frame(|screen| screen.contains("level 4     4 days"))?;

    // Four days at level 4 cost four commits each at the default --commits.
    assert!(
        screen.contains("16 commits in total"),
        "the estimate follows the drawing:\n{screen}"
    );
    // And with two shades on the canvas there is a contrast to report.
    assert!(
        screen.contains("closest shades"),
        "the legibility line appears once there are two shades:\n{screen}"
    );
    assert!(!screen.contains("one shade only"), "{screen}");
    Ok(())
}

#[test]
fn undo_takes_the_drawing_back_and_says_when_there_is_no_more() -> termlens::Result<()> {
    let mut terminal = spawn(&["--draw", "--year", "2027", "--plan", "/dev/null"])?;
    terminal.wait_until(ready)?;

    // Right one column first. The cursor starts at Sunday of week 0, which
    // for 2027 is *outside* the year — the panel draws it `·` and says it
    // costs nothing — and since 0.7.0 the level rows count only days the
    // calendar has, so painting there moves no row. That distinction is the
    // point of the fix, so the test has to respect it.
    terminal.send(Key::Char('l'))?;
    terminal.send(Key::Char('3'))?;
    terminal.wait_until(|screen| screen.contains("level 3     1 day "))?;
    terminal.send(Key::Char('u'))?;
    let screen = terminal.wait_frame(|screen| screen.contains("undone"))?;
    assert!(screen.contains("level 3     0 days"), "{screen}");

    terminal.send(Key::Char('u'))?;
    terminal.wait_until(|screen| screen.contains("nothing to undo"))?;
    Ok(())
}

#[test]
fn the_help_overlay_lists_the_keys_and_closes_again() -> termlens::Result<()> {
    let mut terminal = spawn(&["--draw", "--year", "2027", "--plan", "/dev/null"])?;
    terminal.wait_until(ready)?;

    terminal.send(Key::Char('?'))?;
    let screen = terminal.wait_frame(|screen| screen.contains("Drawing on the year"))?;
    assert!(screen.contains("undo"), "{screen}");
    assert!(screen.contains("right-click clears"), "{screen}");

    terminal.send(Key::Char('?'))?;
    terminal.wait_until(|screen| !screen.contains("Drawing on the year"))?;
    Ok(())
}

#[test]
fn a_template_can_be_opened_edited_and_saved() -> termlens::Result<()> {
    let output = scratch("edited.art");
    let _ = std::fs::remove_file(&output);
    let mut terminal = spawn(&[
        "--template",
        "dragon",
        "--draw",
        "--year",
        "2027",
        "--plan",
        "/dev/null",
        "-o",
        output.to_str().expect("a UTF-8 path"),
    ])?;
    let screen = terminal.wait_frame(ready)?;
    assert!(screen.contains("Dragon"), "opened the template:\n{screen}");
    assert!(screen.contains("53x7"), "{screen}");

    terminal.send(Key::Char('s'))?;
    terminal.wait_until(|screen| screen.contains("saved"))?;
    terminal.send(Key::Char('q'))?;
    terminal.wait_exit()?;

    let body = std::fs::read_to_string(&output).expect("the saved picture");
    let canvas = mossaic::art::Canvas::parse(&body).expect("it is a canvas");
    assert_eq!(canvas.width(), 53);
    assert_eq!(
        canvas,
        mossaic::templates::find("dragon").expect("dragon").canvas,
        "saved unchanged, because nothing was drawn on it"
    );
    let _ = std::fs::remove_file(&output);
    Ok(())
}

#[test]
fn quitting_puts_the_terminal_back() -> termlens::Result<()> {
    let mut terminal = spawn(&["--draw", "--year", "2027", "--plan", "/dev/null"])?;
    terminal.wait_until(ready)?;
    terminal.send(Key::Char('q'))?;
    let status = terminal.wait_exit()?;
    assert!(status.success(), "left cleanly: {status}");
    Ok(())
}

#[test]
fn an_unsaved_drawing_is_not_lost_quietly() -> termlens::Result<()> {
    let mut terminal = spawn(&["--draw", "--year", "2027", "--plan", "/dev/null"])?;
    terminal.wait_until(ready)?;
    // Inside the year: see the note in `undo_takes_the_drawing_back`.
    terminal.send(Key::Char('l'))?;
    terminal.send(Key::Char('4'))?;
    terminal.wait_until(|screen| screen.contains("level 4     1 day "))?;
    terminal.send(Key::Char('q'))?;
    terminal.wait_exit()?;

    // Printed after the alternate screen is given back, so it is readable
    // rather than painted over on the way out.
    let screen = terminal.screen();
    assert!(
        screen.contains("not saved"),
        "leaving with unsaved work should say so:\n{screen}"
    );
    Ok(())
}

/// A day the picture does not cover is **free**, and the report has to say so.
///
/// Both a day the picture wants dark and a day outside it have a `need` of
/// zero, and the advice for them is opposite: one must be left alone or the
/// drawing is damaged, the other is nobody's business. Reading the number
/// rather than the intent told people to stay dark on every day after the
/// picture ends.
#[test]
fn a_day_outside_the_picture_is_free_not_dark() -> termlens::Result<()> {
    let art = scratch("outside.art");
    // Three lit columns, placed early, so a day late in the year is plainly
    // outside them.
    std::fs::write(
        &art,
        "# name: Bar\n# description: three columns\n\n444\n444\n444\n444\n444\n444\n444\n",
    )
    .expect("write");

    let calendar = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("art/vyncint-2027.json");
    let mut terminal = spawn(&[
        "--matrix",
        art.to_str().expect("a UTF-8 path"),
        "--year",
        "2027",
        "--start-week",
        "2",
        "--track",
        "--merge",
        calendar.to_str().expect("a UTF-8 path"),
        // Deep in the year and nowhere near columns 2 to 4 — **and a day that
        // already has contributions**. That second half is the whole test: a
        // day outside the picture with nothing on it is not recorded at all,
        // so it takes the "no entry" path and never reaches the branch this
        // is about. The first version of this test used a quiet day and
        // passed against the bug it was written for.
        "--today",
        "2027-06-15",
        "--plan",
        "/dev/null",
        "--no-color",
    ])?;
    terminal.wait_exit()?;
    let screen = terminal.screen();

    assert!(
        screen.contains("outside the picture"),
        "a day the picture does not reach is free:\n{screen}"
    );
    assert!(
        !screen.contains("today        must stay dark"),
        "and must not be told to stay dark:\n{screen}"
    );
    let _ = std::fs::remove_file(&art);
    Ok(())
}

/// The other half: a day the picture *does* want dark still says so.
#[test]
fn a_dark_day_inside_the_picture_still_says_stay_dark() -> termlens::Result<()> {
    let art = scratch("inside.art");
    // A hole in the middle of a block: row 3, column 1 is dark.
    std::fs::write(
        &art,
        "# name: Ring\n# description: a hole in the middle\n\n444\n444\n444\n404\n444\n444\n444\n",
    )
    .expect("write");

    let calendar = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("art/vyncint-2027.json");
    // 2027-01-13 is the Wednesday of calendar column 2, which is the dark cell.
    let mut terminal = spawn(&[
        "--matrix",
        art.to_str().expect("a UTF-8 path"),
        "--year",
        "2027",
        "--start-week",
        "1",
        "--track",
        "--merge",
        calendar.to_str().expect("a UTF-8 path"),
        "--today",
        "2027-01-13",
        "--plan",
        "/dev/null",
        "--no-color",
    ])?;
    terminal.wait_exit()?;
    let screen = terminal.screen();
    assert!(
        screen.contains("must stay dark"),
        "the hole in the ring is still a day to leave alone:\n{screen}"
    );
    let _ = std::fs::remove_file(&art);
    Ok(())
}

// ------------------------------------------------------- signals

/// A signal must hand the terminal back before it kills the process.
///
/// This is the out-of-process behaviour a PTY harness exists for: what is
/// wrong is *what was not written to the tty*, so nothing in-process can see
/// it. Before 0.7.0, `kill -INT` on either binary emitted **zero bytes**
/// after the signal — leaving the shell inside the alternate screen with
/// mouse tracking on, ECHO/ICANON/ISIG off, and no working Ctrl-C. The cure
/// is to type `reset` blind, which a first-time user does not know, and
/// nothing on screen says so.
///
/// The project had already decided this state was unacceptable: `main`
/// installs a panic hook and says why. A signal reached the same state by a
/// path with no guard at all, and `mossaic-art --draw` had neither guard.
///
/// Ctrl-C *typed into* the editor is a key, handled by the event loop; the
/// damage always needed an actual signal, which is why `send(Key::Ctrl('c'))`
/// would not reproduce it.
/// Unix only: Windows has no POSIX signals, so there is nothing to deliver
/// and nothing the restore could be asserted against.
#[cfg(unix)]
fn a_signal_gives_the_terminal_back(
    signal: termlens::Signal,
    expect: &str,
) -> termlens::Result<()> {
    let out = scratch("sig.art");
    let mut terminal = spawn(&["--draw", "--year", "2027", "-o", out.to_str().unwrap()])?;
    // Sync on the editor having painted: signalling a process that has not
    // yet taken the terminal proves nothing about giving it back.
    terminal.wait_frame(ready)?;

    terminal.signal(signal)?;
    let status = terminal.wait_exit()?;

    // Still death-by-signal. A process that swallowed the signal and exited
    // 0 would teach a shell's `$?`, a `timeout` wrapper and a supervisor the
    // wrong thing about why it stopped.
    let named = status
        .signal()
        .unwrap_or_else(|| panic!("must still die of the signal, got {status}"));
    assert!(
        named.contains(expect),
        "expected {expect}, got {named} ({status})"
    );

    // And the terminal is back. Asserted on the emulated *state* rather than
    // on the bytes: the emulator consumes the escape sequences, and the
    // state they leave behind is what the user's shell would inherit — which
    // is the thing that was wrong. Before the fix, zero bytes reached the tty
    // after the signal, so all three of these stayed as the editor left them.
    let screen = terminal.screen();
    assert!(
        !screen.alternate_screen(),
        "{expect} left the shell inside the alternate screen"
    );
    assert!(
        screen.mouse_modes().is_empty(),
        "{expect} left mouse reporting on: {:?}",
        screen.mouse_modes()
    );
    let (_, _, visible) = screen.cursor();
    assert!(visible, "{expect} left the cursor hidden");
    let _ = std::fs::remove_file(&out);
    Ok(())
}

#[cfg(unix)]
#[test]
fn sigterm_gives_the_terminal_back() -> termlens::Result<()> {
    a_signal_gives_the_terminal_back(termlens::Signal::Term, "Terminated")
}

#[cfg(unix)]
#[test]
fn sigint_gives_the_terminal_back() -> termlens::Result<()> {
    a_signal_gives_the_terminal_back(termlens::Signal::Int, "Interrupt")
}

#[cfg(unix)]
#[test]
fn sighup_gives_the_terminal_back() -> termlens::Result<()> {
    a_signal_gives_the_terminal_back(termlens::Signal::Hup, "Hangup")
}

// ------------------------------------------------------- colour

/// The colour of the first cell on screen holding `glyph`.
fn colour_of(screen: &Screen, glyph: char) -> Option<termlens::Color> {
    let (row, col) = screen.find_by(|cell| cell.contents().contains(glyph))?;
    Some(screen.cell(row, col)?.style().fg)
}

/// The editor and the glyph checker drew the dark theme in truecolour
/// whatever the terminal was, while the chart beside them followed both
/// `COLORTERM` and the background (#143).
#[test]
fn the_editor_paints_in_the_colours_the_chart_would_use() -> termlens::Result<()> {
    let editor = |truecolor: bool, background: (u8, u8, u8)| {
        let mut builder = Terminal::builder()
            .size(SIZE.0, SIZE.1)
            .env_clear()
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .timeout(Duration::from_secs(20))
            .background_rgb(background.0, background.1, background.2)
            .args(["--draw", "--year", "2027", "--plan", "/dev/null"]);
        if truecolor {
            builder = builder.env("COLORTERM", "truecolor");
        }
        builder.spawn(env!("CARGO_BIN_EXE_mossaic-art"))
    };

    // No COLORTERM: the chart's 256-colour ramp, empty day first.
    let mut t = editor(false, (0, 0, 0))?;
    let screen = t.wait_frame(ready)?;
    assert_eq!(
        colour_of(&screen, '█'),
        Some(termlens::Color::Indexed(236)),
        "{screen}"
    );

    // A white terminal: Primer's light theme, whose empty day is #eff2f5.
    let mut t = editor(true, (0xff, 0xff, 0xff))?;
    let screen = t.wait_frame(ready)?;
    assert_eq!(
        colour_of(&screen, '█'),
        Some(termlens::Color::Rgb(0xef, 0xf2, 0xf5)),
        "{screen}"
    );
    Ok(())
}

#[test]
fn the_glyph_checker_shows_the_cells_the_chart_would_draw() -> termlens::Result<()> {
    let glyphs = |truecolor: bool, background: (u8, u8, u8)| -> termlens::Result<Screen> {
        let mut builder = Terminal::builder()
            .size(SIZE.0, SIZE.1)
            .env_clear()
            .timeout(Duration::from_secs(20))
            .background_rgb(background.0, background.1, background.2);
        if truecolor {
            builder = builder.env("COLORTERM", "truecolor");
        }
        let mut t = builder.spawn(env!("CARGO_BIN_EXE_mossaic-glyphs"))?;
        assert!(t.wait_exit()?.success());
        Ok(t.screen())
    };
    let rounded = '\u{1FB2B}';
    assert_eq!(
        colour_of(&glyphs(false, (0, 0, 0))?, rounded),
        Some(termlens::Color::Indexed(236))
    );
    assert_eq!(
        colour_of(&glyphs(true, (0xff, 0xff, 0xff))?, rounded),
        Some(termlens::Color::Rgb(0xef, 0xf2, 0xf5)),
        "a light terminal gets the light theme's empty day"
    );
    Ok(())
}

/// The editor asks the terminal what it is now, so it inherits the chart's
/// problem with an answer that misses the probe: `11;rgb:0d0d/1111/1717`
/// arrives as keys, and here digits paint (#140, #143).
#[test]
fn a_late_reply_does_not_paint_the_canvas() -> termlens::Result<()> {
    let mut t = Terminal::builder()
        .size(SIZE.0, SIZE.1)
        .env_clear()
        .env("COLORTERM", "truecolor")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .timeout(Duration::from_secs(20))
        .answer_queries(false)
        .args(["--draw", "--year", "2027", "--plan", "/dev/null"])
        .spawn(env!("CARGO_BIN_EXE_mossaic-art"))?;
    t.wait_frame(ready)?;
    // Onto a day the year holds, so a paint would be counted.
    t.send(Key::Char('l'))?;
    t.send(Key::Char('l'))?;
    t.wait_frame(|s| s.contains("Sun 10 Jan 2027"))?;

    t.send_str("\x1b_Gi=7379;OK\x1b\\\x1b]11;rgb:0d0d/1111/1717\x1b\\")?;
    t.send(Key::Char('j'))?;
    let screen = t.wait_frame(|s| s.contains("Mon 11 Jan 2027"))?;
    assert!(
        screen.contains("brush 4") && !screen.contains("level 1     1 day"),
        "the reply painted:\n{screen}"
    );
    Ok(())
}
