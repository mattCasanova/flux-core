// What a parser costs on a file of what a program wrote, with no
// screen behind it: every call lands in a keeper that only counts.
// `vte` is the parser Flux uses today and the line to beat; the
// core's own is timed beside it as it is built. The counts are the
// answer, and every way must give the same ones for the same file. It
// reads a clock, so it is an example and no test. The instructions it
// ran are counted from outside (`scripts/bench-parser.sh`), less
// those of a run that parses nothing.
//
//   cargo run -p flux-core-parser --release --example bench -- FILE WAY [BYTES_A_READ]

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Instant;

use flux_core_judge::{Counted, Heard, Old, as_a_pty_gives};
use flux_core_parser::{
    Charset, CharsetSlot, CursorShape, CursorStyle, KeyboardApply, KeyboardModes, LineErase, Link,
    Look, Mode, ModifyOtherKeys, Parser, PrivateMode, Rgb, ScreenErase, Sink, TabClear, TextPath,
    TextUpdate,
};

// The most a read of a PTY gives on a Mac.
const BYTES_A_READ: usize = 1024;
const VTE: &str = "vte";
const CORE: &str = "core";
// Reads the file and parses nothing: what the program costs before
// its work begins, to be taken off the others' counts.
const NOTHING: &str = "nothing";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let (Some(file), Some(way)) = (args.next(), args.next()) else {
        return usage("a file and a way are both needed");
    };
    let bytes_a_read = match args.next().map(|named| named.parse::<usize>()) {
        None => BYTES_A_READ,
        Some(Ok(named)) if named > 0 => named,
        Some(_) => return usage("the bytes a read is not a whole number, or is nought"),
    };
    let written = match fs::read(&file) {
        Ok(written) => as_a_pty_gives(&written),
        Err(error) => return usage(&format!("{file} could not be read: {error}")),
    };

    let began = Instant::now();
    let Some(counted) = parsed(&way, &written, bytes_a_read) else {
        return usage(&format!("`{way}` is no way to parse"));
    };
    let took = began.elapsed();
    say(&format!(
        "{way}: {} bytes in reads of {bytes_a_read}, {} characters, {} calls, {:.2} ms",
        written.len(),
        counted.characters,
        counted.calls,
        took.as_secs_f64() * 1_000.0_f64
    ));
    ExitCode::SUCCESS
}

fn parsed(way: &str, written: &[u8], bytes_a_read: usize) -> Option<Counted> {
    let reads = written.chunks(bytes_a_read);
    if way == NOTHING {
        return Some(Counted::default());
    }
    if way == VTE {
        let mut old = Old::new();
        let mut heard = Heard(Counted::default());
        for read in reads {
            old.read(read, &mut heard);
        }
        return Some(heard.0);
    }
    if way == CORE {
        let mut parser = Parser::new();
        let mut counts = Counts::default();
        for read in reads {
            let mut rest = read;
            while !rest.is_empty() {
                let step = parser.next(rest, &mut counts);
                rest = rest.get(step.read..).unwrap_or_default();
            }
        }
        return Some(counts.0);
    }
    None
}

// The core's sink that only counts, as `vte`'s keeper does: a
// character for each one printed, a call for each call `vte` would
// make. A run is counted as its characters and written nowhere.
#[derive(Default)]
struct Counts(Counted);

fn as_u64(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

macro_rules! counts {
    ($( $name:ident ( $( $kind:ty ),* ) )*) => {
        $(
            fn $name(&mut self $(, _: $kind)*) {
                self.0.calls += 1;
            }
        )*
    };
}

impl Sink for Counts {
    fn character(&mut self, _: char) {
        self.0.characters += 1;
    }

    fn ascii(&mut self, run: &[u8]) {
        self.0.characters += as_u64(run.len());
    }

    fn text(&mut self, run: &str) {
        self.0.characters += as_u64(run.chars().count());
    }

    fn repeat(&mut self, _: char, times: u16) {
        self.0.characters += u64::from(times);
    }

    counts! {
        bell() backspace() tab(u16) line_feed() carriage_return() substitute()
        shift_charset(CharsetSlot) set_charset(CharsetSlot, Charset)
        reverse_index() set_tab_stop() save_cursor() restore_cursor() alignment_test()
        set_keypad_application() unset_keypad_application() reset()
        go_to(u16, u16) go_to_row(u16) go_to_column(u16) up(u16) down(u16) forward(u16)
        backward(u16) down_and_return(u16) up_and_return(u16) forward_tabs(u16)
        backward_tabs(u16) insert_blanks(u16) erase_characters(u16) delete_characters(u16)
        insert_lines(u16) delete_lines(u16) scroll_up(u16) scroll_down(u16)
        erase_line(LineErase) erase_screen(ScreenErase) clear_tabs(TabClear) set_tabs(u16)
        set_scroll_region(u16, Option<u16>) look(Look) set_mode(Mode) unset_mode(Mode)
        set_private_mode(PrivateMode) unset_private_mode(PrivateMode)
        identify(Option<char>) device_status(u16) report_mode(Mode)
        report_private_mode(PrivateMode) report_size_in_pixels() report_size_in_cells()
        report_keyboard_modes() report_modify_other_keys()
        set_cursor_style(Option<CursorStyle>) set_cursor_shape(CursorShape)
        push_keyboard_modes(KeyboardModes) pop_keyboard_modes(u16)
        set_keyboard_modes(KeyboardModes, KeyboardApply) set_modify_other_keys(ModifyOtherKeys)
        set_text_path(TextPath, TextUpdate) set_title(Option<&str>) push_title() pop_title()
        set_color(u16, Rgb) ask_color(&str, u16, &str) reset_color(u16)
        set_link(Option<Link<'_>>) clipboard_store(u8, &[u8]) clipboard_load(u8, &str)
    }
}

#[expect(
    clippy::print_stdout,
    reason = "an example run by hand, whose one result is the line it prints"
)]
fn say(line: &str) {
    println!("{line}");
}

#[expect(
    clippy::print_stderr,
    reason = "an example run by hand: what was wrong with how it was run"
)]
fn usage(wrong: &str) -> ExitCode {
    eprintln!("bench: {wrong}\nbench FILE WAY [BYTES_A_READ], where WAY is vte, core or nothing");
    ExitCode::FAILURE
}
