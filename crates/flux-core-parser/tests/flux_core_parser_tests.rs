// The core's parser held to `vte`'s on the same bytes: the same
// calls, in the same order, however the bytes are cut into reads.
//
// Clippy counts only what is under `#[cfg(test)]` as test code:
// without it, it refuses these tests and the panics they use.
#![cfg(test)]

mod support;

use std::collections::BTreeSet;

use flux_core_judge::{CALLS, Call, Cut, calls, long_lines, mix, short_lines, without_escapes};
use flux_core_parser::{
    Charset, CharsetSlot, Color, CursorShape, KeyboardApply, KeyboardModes, LineErase, Look, Mode,
    ModifyOtherKeys, Named, Parser, PrivateMode, Rgb, ScreenErase, Sink, TabClear, TextPath,
    TextUpdate,
};
use support::{Told, told};

// `vte` has three calls the sink has none for, each for a reason:
// its layer never makes `newline`; the pointer's shape is handed on
// by name, as text, and is checked by the OSC's bytes; `input` is
// the sink's `character`.
const NOT_THE_SINKS: [&str; 1] = ["newline"];

fn every_plain_call_once(told: &mut Told) {
    told.bell();
    told.backspace();
    told.tab(1);
    told.line_feed();
    told.carriage_return();
    told.substitute();
    told.shift_charset(CharsetSlot::G1);
    told.set_charset(CharsetSlot::G0, Charset::LineDrawing);
    told.reverse_index();
    told.set_tab_stop();
    told.save_cursor();
    told.restore_cursor();
    told.alignment_test();
    told.set_keypad_application();
    told.unset_keypad_application();
    told.reset();
    told.go_to(1, 2);
    told.go_to_row(1);
    told.go_to_column(2);
    told.up(1);
    told.down(1);
    told.forward(1);
    told.backward(1);
    told.down_and_return(1);
    told.up_and_return(1);
    told.forward_tabs(1);
    told.backward_tabs(1);
    told.insert_blanks(1);
    told.erase_characters(1);
    told.delete_characters(1);
    told.insert_lines(1);
    told.delete_lines(1);
    told.scroll_up(1);
    told.scroll_down(1);
    told.erase_line(LineErase::All);
    told.erase_screen(ScreenErase::Saved);
    told.clear_tabs(TabClear::All);
    told.set_tabs(8);
    told.set_scroll_region(1, Some(5));
}

fn every_call_with_a_kind_once(told: &mut Told) {
    told.look(Look::Foreground(Color::Named(Named::Red)));
    told.set_mode(Mode::Insert);
    told.unset_mode(Mode::Unknown(9));
    told.set_private_mode(PrivateMode::SyncUpdate);
    told.unset_private_mode(PrivateMode::Unknown(47));
    told.identify(Some('>'));
    told.device_status(6);
    told.report_mode(Mode::LineFeedNewLine);
    told.report_private_mode(PrivateMode::ShowCursor);
    told.report_size_in_pixels();
    told.report_size_in_cells();
    told.report_keyboard_modes();
    told.report_modify_other_keys();
    told.set_cursor_style(None);
    told.set_cursor_shape(CursorShape::Beam);
    told.push_keyboard_modes(KeyboardModes(1));
    told.pop_keyboard_modes(1);
    told.set_keyboard_modes(KeyboardModes(3), KeyboardApply::Union);
    told.set_modify_other_keys(ModifyOtherKeys::EnableAll);
    told.set_text_path(TextPath::LeftToRight, TextUpdate::DataToPresentation);
    told.set_title(Some("a title"));
    told.push_title();
    told.pop_title();
    told.set_color(
        1,
        Rgb {
            red: 1,
            green: 2,
            blue: 3,
        },
    );
    told.ask_color("10", 256, "\x07");
    told.reset_color(1);
    told.set_link(None);
    told.clipboard_store(b'c', b"aGk=");
    told.clipboard_load(b'c', "\x07");
}

#[test]
fn the_sink_has_a_call_for_each_of_vtes_but_the_ones_named() {
    let mut told = Told::default();
    every_plain_call_once(&mut told);
    every_call_with_a_kind_once(&mut told);
    let made: BTreeSet<&str> = told
        .calls()
        .iter()
        .filter_map(|call| match call {
            Call::Named { name, .. } => Some(*name),
            Call::Character(_) => None,
        })
        .chain(NOT_THE_SINKS)
        .collect();
    // The one call the judge's list leaves out, as it is written by hand there.
    let vtes: BTreeSet<&str> = CALLS.iter().copied().chain(["set_keyboard_mode"]).collect();
    assert_eq!(made, vtes);
}

#[test]
fn text_reaches_a_sink_that_hears_only_characters() {
    let mut told = Told::default();
    told.ascii(b"ab");
    told.text("é");
    told.repeat('x', 2);
    assert_eq!(told.calls(), ['a', 'b', 'é', 'x', 'x'].map(Call::Character));
}

const SEEDS: u64 = 400;
const PIECES: usize = 40;
const SMALL_READS: [usize; 5] = [1, 2, 3, 5, 7];

fn every_cut(bytes: &[u8]) -> Vec<Cut> {
    let mut cuts: Vec<Cut> = vec![Cut::Whole];
    cuts.extend((1..bytes.len()).map(Cut::At));
    cuts.extend(SMALL_READS.map(Cut::Each));
    cuts
}

// The judge is `vte` fed the bytes in one read: cut into reads it
// loses and prints bytes it should not (`flux-core-judge`'s tests),
// and the core's parser must not.
fn holds_to_vte_at_every_cut(bytes: &[u8], what: &str) {
    let judge = calls(bytes, Cut::Whole);
    for cut in every_cut(bytes) {
        assert_eq!(told(bytes, cut), judge, "{what}, {cut:?}");
    }
}

#[test]
fn text_and_controls_give_vtes_calls_at_every_cut() {
    for seed in 0..SEEDS {
        let bytes = without_escapes(&mix(seed, PIECES));
        holds_to_vte_at_every_cut(&bytes, &format!("seed {seed}"));
    }
}

#[test]
fn the_floods_with_no_sequence_in_them_give_vtes_calls() {
    holds_to_vte_at_every_cut(&short_lines(60), "short lines");
    holds_to_vte_at_every_cut(&long_lines(1), "long lines");
}

#[test]
fn a_character_cut_by_a_read_is_whole_and_takes_nothing_after_it() {
    holds_to_vte_at_every_cut("café à la crème\n naïve 日本語 🙂!".as_bytes(), "french");
    // The ways a start can fail to go on: a control, a character, a
    // second start, the wrong second byte for its first, a C1.
    for bytes in [
        &b"\xc3\x0aa"[..],
        b"\xc3a",
        b"\xc3\xc3\xa9",
        b"\xe2\x82\x0d\xac",
        b"\xf0\x9f\x99!",
        b"\xc0\x80",
        b"\xe0\x80\x80",
        b"\xed\xa0\x80",
        b"\xf0\x80\x80\x80",
        b"\xf4\x90\x80\x80",
        b"\xc2\x85a",
        b"a\x80\x9f\xa0\xbf\xff",
        b"\xf0\x9f\x98\x80",
    ] {
        holds_to_vte_at_every_cut(bytes, &format!("{bytes:x?}"));
    }
}

// A sink that holds the parser to what it says of a run.
#[derive(Default)]
struct Runs {
    printed: String,
}

impl Sink for Runs {
    fn character(&mut self, character: char) {
        self.printed.push(character);
    }

    fn ascii(&mut self, run: &[u8]) {
        assert!(!run.is_empty(), "an empty run");
        for &byte in run {
            assert!(
                (0x20..=0x7E).contains(&byte),
                "{byte:#04x} in a run said to be ASCII"
            );
            self.printed.push(char::from(byte));
        }
    }

    fn text(&mut self, run: &str) {
        assert!(!run.is_empty(), "an empty run");
        assert!(!run.is_ascii(), "a run of ASCII handed over as text");
        for character in run.chars() {
            assert!(!character.is_control(), "{character:?} in a run of text");
        }
        self.printed.push_str(run);
    }
}

#[test]
fn a_run_said_to_be_ascii_is_and_a_run_of_text_holds_no_control() {
    for seed in 0..SEEDS {
        let bytes = without_escapes(&mix(seed, PIECES));
        for cut in every_cut(&bytes).into_iter().step_by(7) {
            let mut parser = Parser::new();
            let mut runs = Runs::default();
            for read in flux_core_judge::pieces(&bytes, cut) {
                parser.next(read, &mut runs);
            }
        }
    }
}

// Every character there is, past ASCII, cut at each place it can be.
#[test]
fn every_character_comes_whole_however_it_is_cut() {
    for scalar in 0x80..=0x0010_FFFF_u32 {
        let Some(character) = char::from_u32(scalar) else {
            continue;
        };
        let mut buffer = [0; 4];
        let bytes = character.encode_utf8(&mut buffer).as_bytes();
        let wanted = if character.is_control() {
            String::new()
        } else {
            character.to_string()
        };
        for place in 1..bytes.len() {
            let (before, after) = bytes.split_at(place);
            let mut parser = Parser::new();
            let mut runs = Runs::default();
            parser.next(before, &mut runs);
            parser.next(after, &mut runs);
            assert_eq!(runs.printed, wanted, "U+{scalar:04X} cut at {place}");
        }
    }
}
