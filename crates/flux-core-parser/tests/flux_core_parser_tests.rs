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
                parser.all(read, &mut runs);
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
            parser.all(before, &mut runs);
            parser.all(after, &mut runs);
            assert_eq!(runs.printed, wanted, "U+{scalar:04X} cut at {place}");
        }
    }
}

const EVERY_BYTE: u16 = 256;
const MACHINE_SEEDS: u64 = 2000;

// The machine is held to `vte`'s machine, fed whole, as the parser
// is to `vte`'s layer: the same things found, with the same numbers
// and marks, wherever the bytes are cut.
fn finds_what_vte_finds(bytes: &[u8], what: &str) {
    let judge = flux_core_judge::found(bytes, Cut::Whole);
    for cut in every_cut(bytes) {
        assert_eq!(
            support::finds::found(bytes, cut),
            judge,
            "{what}, {cut:?}, {bytes:x?}"
        );
    }
}

#[test]
fn the_machine_finds_what_vtes_does_at_every_cut() {
    for seed in 0..MACHINE_SEEDS {
        finds_what_vte_finds(&mix(seed, PIECES), &format!("seed {seed}"));
    }
}

// Every way into a sequence, then every byte there is, then a way
// out: each cell of the table, and the byte after.
#[test]
fn every_byte_in_every_state_is_as_vte_has_it() {
    let heads: [&[u8]; 14] = [
        b"\x1b",
        b"\x1b ",
        b"\x1b[",
        b"\x1b[1",
        b"\x1b[1;",
        b"\x1b[?",
        b"\x1b[1 ",
        b"\x1b[1 1",
        b"\x1bP",
        b"\x1bP1",
        b"\x1bP1 ",
        b"\x1bP1 1",
        b"\x1bPq",
        b"\x1b]0;a",
    ];
    let tail = b"1;2m\x1b\\a\x07b";
    for head in heads.iter().chain(&[&b"\x1bX"[..], b"\x1b_", b"\x1b^"]) {
        for first in 0..EVERY_BYTE {
            for second in [
                0x1B_u16, 0x18, 0x30, 0x3A, 0x3B, 0x3F, 0x20, 0x6D, 0x9C, 0x07, 0x7F,
            ] {
                let mut bytes = head.to_vec();
                bytes.extend([first, second].map(|byte| u8::try_from(byte).unwrap_or(0)));
                bytes.extend(tail);
                finds_what_vte_finds(&bytes, "a byte in a state");
            }
        }
    }
}

#[test]
fn numbers_and_parts_past_the_most_kept_are_as_vte_has_them() {
    for count in 28..40_usize {
        for separator in [";", ":"] {
            let numbers = vec!["7"; count].join(separator);
            for close in ["m", ";m", " q", "\x1b\\"] {
                finds_what_vte_finds(format!("\x1b[{numbers}{close}").as_bytes(), "a CSI");
                finds_what_vte_finds(format!("\x1bP{numbers}{close}").as_bytes(), "a string");
            }
        }
    }
    for count in 0..20_usize {
        let parts = vec!["ab"; count].join(";");
        finds_what_vte_finds(format!("\x1b]{parts}\x07").as_bytes(), "an OSC");
        finds_what_vte_finds(format!("\x1b]{parts};\x1b\\").as_bytes(), "an OSC");
    }
    finds_what_vte_finds(b"\x1b[99999999;65535;65536m", "a number past the most");
    finds_what_vte_finds(b"\x1b[!\"#$%m\x1b(((B", "more intermediates than are kept");
}

#[test]
fn every_sequence_gives_vtes_calls_at_every_cut() {
    for seed in 0..MACHINE_SEEDS {
        let bytes = mix(seed, PIECES);
        let judge = calls(&bytes, Cut::Whole);
        for cut in every_cut(&bytes) {
            assert_eq!(told(&bytes, cut), judge, "seed {seed}, {cut:?}, {bytes:x?}");
        }
    }
}

fn gives_vtes_calls(bytes: &[u8]) {
    let judge = calls(bytes, Cut::Whole);
    assert_eq!(
        told(bytes, Cut::Whole),
        judge,
        "{:?}",
        String::from_utf8_lossy(bytes)
    );
    assert_eq!(
        told(bytes, Cut::Each(1)),
        judge,
        "{:?}",
        String::from_utf8_lossy(bytes)
    );
}

const NUMBERS: [&str; 34] = [
    "", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "14", "18", "22", "23", "65535", "99999",
    ";", ";5", "0;0", "1;2", "2;3", "3;1", "4;0", "4;1", "4;2", "4;3", "5;7;9", "4:9", "4;9",
    "0:1", "1:1;2", "7;", ";;3",
];

// Every last byte a CSI can have, under every mark, with numbers
// that are each some call's edge.
#[test]
fn every_csi_means_what_it_does_to_vte() {
    for last in 0x40..=0x7E_u8 {
        for before in ["", "?", ">", "<", "="] {
            for after in ["", " ", "$", "#", " $"] {
                for numbers in NUMBERS {
                    let last = char::from(last);
                    let sequence = format!("\x1b[{before}{numbers}{after}{last}");
                    gives_vtes_calls(sequence.as_bytes());
                    gives_vtes_calls(format!("\u{e9}{sequence}{sequence}").as_bytes());
                }
            }
        }
    }
}

#[test]
fn every_escape_means_what_it_does_to_vte() {
    for last in 0x30..=0x7E_u8 {
        for intermediates in [
            "", "(", ")", "*", "+", "#", " ", "-", "((", "(#", "(((", "%",
        ] {
            // The four that open a string are closed again.
            let sequence = format!("\x1b{intermediates}{}a\x1b\\b\x18", char::from(last));
            gives_vtes_calls(sequence.as_bytes());
        }
    }
}

#[test]
fn every_look_means_what_it_does_to_vte() {
    let colors = [
        "2;1;2;3",
        "2;255;255;255",
        "2;256;1;2",
        "2;1;2",
        "2;1",
        "2",
        "5;7",
        "5;255",
        "5;256",
        "5",
        "",
        "7;1",
        "2;1;2;3;4",
        "5;7;1",
        "2:1:2:3",
        "5:7",
        "2;1:9;2:9;3:9",
    ];
    let in_one = [
        "2:1:2:3",
        "2::1:2:3",
        "2:9:1:2:3",
        "2:1:2",
        "2:1:2:256",
        "5:7",
        "5:256",
        "5",
        "2",
        "7:1",
        "5:7:9",
        "2::1:2:3:4",
        "",
        ":",
        "2:::1:2:3",
        "5::7",
        "5:::::7",
    ];
    for number in 0..=110_u16 {
        gives_vtes_calls(format!("\x1b[{number}m").as_bytes());
        gives_vtes_calls(format!("\x1b[1;{number};3m").as_bytes());
        for sub in 0..=6_u16 {
            gives_vtes_calls(format!("\x1b[{number}:{sub}m").as_bytes());
            gives_vtes_calls(format!("\x1b[{number}:{sub}:1;3m").as_bytes());
        }
    }
    for ground in [38_u16, 48, 58] {
        for color in colors {
            gives_vtes_calls(format!("\x1b[{ground};{color}m").as_bytes());
            gives_vtes_calls(format!("\x1b[1;{ground};{color};3;4m").as_bytes());
        }
        for color in in_one {
            gives_vtes_calls(format!("\x1b[{ground}:{color}m").as_bytes());
            gives_vtes_calls(format!("\x1b[1;{ground}:{color};3;4m").as_bytes());
        }
    }
    gives_vtes_calls(b"\x1b[m\x1b[;m\x1b[;;1m\x1b[0;1;4;31;42;38;5;9;48;2;1;2;3;58;5;1;59m");
}

#[test]
fn every_mode_is_named_as_vte_names_it() {
    for number in (0..=2100_u16).chain([9999, 65535]) {
        for last in ["h", "l", "$p"] {
            gives_vtes_calls(format!("\x1b[{number}{last}\x1b[?{number}{last}").as_bytes());
        }
    }
    gives_vtes_calls(b"\x1b[4;20;7h\x1b[?1;25;1049;2026;47l\x1b[h\x1b[?l\x1b[4:9h\x1b[?25:1;7h");
}

// A repeat prints the last character printed, whatever came between.
#[test]
fn a_repeat_takes_the_last_character_printed() {
    for bytes in [
        &b"\x1b[3b"[..],
        b"a\x1b[3b",
        b"a\x1b[b\x1b[0b\x1b[2b",
        b"ab\x1bc\x1b[2b",
        b"a\n\x1b[1m\x1b[2b",
        b"caf\xc3\xa9\x1b[2b",
        b"a\x7f\x1b[2b",
        b"a\xff\x1b[2b",
        b"a\xc2\x85\x1b[2b",
        b"a\x1b]0;z\x07\x1b[2b",
        b"a\x1b[2b\x1b[2b",
    ] {
        holds_to_vte_at_every_cut_of(bytes);
    }
}

fn holds_to_vte_at_every_cut_of(bytes: &[u8]) {
    let judge = calls(bytes, Cut::Whole);
    for cut in every_cut(bytes) {
        assert_eq!(told(bytes, cut), judge, "{cut:?}, {bytes:x?}");
    }
}

const COLORS: [&str; 40] = [
    "rgb:ff/00/7f",
    "rgb:f/0/7",
    "rgb:fff/000/777",
    "rgb:ffff/0000/7fff",
    "rgb:fffff/0/0",
    "rgb:f/f",
    "rgb:f/f/f/f",
    "rgb://",
    "rgb:",
    "rgb:g/0/0",
    "rgb:+f/0/0",
    "rgb:-f/0/0",
    "rgb: f/0/0",
    "RGB:f/f/f",
    "rgb:F/A/b",
    "#fff",
    "#ffffff",
    "#fffffffff",
    "#ffffffffffff",
    "#ff",
    "#f",
    "#",
    "#ffff",
    "#fffff",
    "#1234567",
    "#12345678",
    "#+f+f+f",
    "#ggg",
    "#abc\u{e9}",
    "#0000000000000000000000000000000000000000000000ff",
    "#00000000000000ff00000000000000ff00000000000000ff",
    "#ffffffffffffffffffffffffffffffffffffffffffffffff",
    "#0123456789abcdef0123456789abcdef0123456789abcdef",
    "?",
    "",
    "red",
    "rgb:ff/00/7f ",
    "#FFF",
    "rgb:0/00/000",
    "rgbi:1/1/1",
];

const ENDS: [&str; 3] = ["\x07", "\x1b\\", "\x18"];
const OSCS: &[&str] = &[
    "",
    ";",
    "0",
    "0;",
    "2;a title",
    "0;  spaced  ",
    "2;a;b;;c",
    "1;icon",
    "0;caf\u{e9}",
    "2;\u{3000}wide\u{3000}",
    "02;x",
    "0;a\tb",
    "4",
    "4;",
    "4;1",
    "4;;",
    "8",
    "8;",
    "8;;",
    "8;;http://a.example/",
    "8;id=x;http://a.example/",
    "8;a=b:id=y:id=z;http://a.example/;b;c",
    "8;id=;u",
    "8;xid=1;u",
    "8;;;",
    "8;id=1;",
    "8;;a;",
    "10",
    "10;",
    "13;?",
    "19;?",
    "22;pointer",
    "22;",
    "22;no-such;x",
    "50;CursorShape=0",
    "50;CursorShape=1",
    "50;CursorShape=2",
    "50;CursorShape=3",
    "50;CursorShape=",
    "50;CursorShape=12",
    "50;cursorshape=1",
    "50",
    "52",
    "52;c",
    "52;c;aGk=",
    "52;;aGk=",
    "52;p;?",
    "52;cs;?",
    "52;c;",
    "52;c;a;b",
    "104",
    "104;",
    "104;1",
    "104;1;2;300;x;4",
    "104;;1",
    "110",
    "111",
    "112",
    "110;x",
    "113",
    "133;A",
    "7;file://host/dir",
    "1337;x",
    "999999999999;x",
    "0;1;2;3;4;5;6;7;8;9;10;11;12;13;14;15;16;17;18",
    "8;;1;2;3;4;5;6;7;8;9;10;11;12;13;14;15;16;17;18",
    "4;1;?;2;?;3;?;4;?;5;?;6;?;7;?;8;?;9;?",
];

#[test]
fn every_color_an_osc_spells_is_as_vte_reads_it() {
    for end in ENDS {
        for color in COLORS {
            for body in [
                format!("4;1;{color}"),
                format!("4;255;{color};256;{color};x;{color};7;{color}"),
                format!("4;1;{color};2"),
                format!("10;{color}"),
                format!("11;{color};{color};{color}"),
                format!("12;{color};{color}"),
                format!("10;{color};x;{color};{color}"),
            ] {
                gives_vtes_calls(format!("\x1b]{body}{end}").as_bytes());
            }
        }
    }
}

#[test]
fn every_osc_means_what_it_does_to_vte() {
    for end in ENDS {
        for body in OSCS {
            gives_vtes_calls(format!("\x1b]{body}{end}").as_bytes());
        }
    }
}

#[test]
fn an_osc_that_is_not_utf8_is_as_vte_has_it() {
    for bytes in [
        &b"\x1b]0;\xff\xfe;ok;\xc3\x07"[..],
        b"\x1b]8;id=\xff;u\x07",
        b"\x1b]8;;u\xff;\xfev\x07",
        b"\x1b]4;1;#\xc3\xa9\xc3\xa9\xc3\xa9\x07",
        b"\x1b]4;\xb1;#fff\x07",
        b"\x1b]52;\xff;\xff\x07",
        b"\x1b]2;a\x9cb\x7fc\x07",
    ] {
        holds_to_vte_at_every_cut_of(bytes);
    }
}

#[derive(Default)]
struct Pointers(Vec<String>);

impl Sink for Pointers {
    fn set_pointer(&mut self, name: &str) {
        self.0.push(name.to_owned());
    }
}

// `vte` names a crate of pointer shapes that the core does not, so
// the kit cannot hear this call: it is held to the bytes sent. The
// parser hands a name on; which names are shapes is the sink's to say.
#[test]
fn a_pointer_is_named_by_osc_22_with_one_part_after_it() {
    let mut parser = Parser::new();
    let mut pointers = Pointers::default();
    let sent = b"\x1b]22;pointer\x07\x1b]22;text\x1b\\\x1b]22;a;b\x07\x1b]22\x07\x1b]22;\xff\x07\x1b]22;\x07";
    parser.all(sent, &mut pointers);
    assert_eq!(pointers.0, ["pointer", "text", ""]);
}

#[derive(Default)]
struct Colors(Vec<(u16, Rgb)>);

impl Sink for Colors {
    fn set_color(&mut self, index: u16, color: Rgb) {
        self.0.push((index, color));
    }
}

// Where the core is not `vte`, on purpose: a part of an old-style
// color past sixteen digits. `vte` shifts by more bits than a number
// has, which stops a build that checks for it and gives a color from
// nowhere in one that does not. To the core it is no color.
#[test]
fn a_color_with_a_part_too_long_to_shift_is_no_color() {
    let mut parser = Parser::new();
    let mut colors = Colors::default();
    let sent = b"\x1b]4;1;#00000000000000000ff00000000000000000ff00000000000000000ff\x07\x1b]4;2;#0000000000000000000000000000000000000000000000000ff\x07\x1b]4;3;#102030\x07";
    parser.all(sent, &mut colors);
    assert_eq!(
        colors.0,
        [(
            3,
            Rgb {
                red: 0x10,
                green: 0x20,
                blue: 0x30
            }
        )]
    );
}

const MOST_OSC_BYTES: usize = 2 * 1024 * 1024;

// Where the core is not `vte`, on purpose: `vte` holds an OSC of any
// length. One byte under the most and at it (the `;` counted), the
// two agree; one past it the core makes no call for the OSC, and reads on after it.
#[test]
fn an_osc_past_the_most_kept_makes_no_call() {
    let sent = |length: usize| {
        let mut bytes = b"\x1b]2;".to_vec();
        bytes.resize(bytes.len() + length, b'x');
        bytes.extend(b"\x07after\x1b]2;next\x07");
        bytes
    };
    for kept in [MOST_OSC_BYTES - 3, MOST_OSC_BYTES - 2] {
        let bytes = sent(kept);
        assert_eq!(
            told(&bytes, Cut::Whole),
            calls(&bytes, Cut::Whole),
            "{kept} bytes"
        );
    }
    for cut in [Cut::Whole, Cut::Each(4096)] {
        let over = told(&sent(MOST_OSC_BYTES - 1), cut);
        assert_eq!(over, calls(b"after\x1b]2;next\x07", Cut::Whole), "{cut:?}");
    }
}

// The stops are held to a stand-in for Flux's own reader: the same
// things found, just after the same byte, however the bytes are cut.
fn stops_where_the_reader_does(bytes: &[u8], cuts: &[Cut]) {
    let judge = flux_core_judge::stops(bytes);
    for cut in cuts {
        let stops = support::stopped::stopped(bytes, *cut);
        assert_eq!(
            stops,
            judge,
            "{cut:?}, {:?}",
            String::from_utf8_lossy(bytes)
        );
    }
}

#[test]
fn the_parser_stops_where_the_reader_does_at_every_cut() {
    for seed in 0..MACHINE_SEEDS {
        let bytes = mix(seed, PIECES);
        stops_where_the_reader_does(&bytes, &every_cut(&bytes));
    }
}

#[test]
fn every_csi_and_escape_is_a_stop_or_not_as_the_reader_has_it() {
    let both = [Cut::Whole, Cut::Each(1)];
    for last in 0x40..=0x7E_u8 {
        for before in ["", "?", ">", "<", "="] {
            for after in ["", " ", "$", " $"] {
                for numbers in NUMBERS {
                    let sequence = format!("\x1b[{before}{numbers}{after}{}", char::from(last));
                    stops_where_the_reader_does(
                        format!("a{sequence}b{sequence}").as_bytes(),
                        &both,
                    );
                }
            }
        }
    }
    for last in 0x30..=0x7E_u8 {
        for intermediates in ["", "(", "#", "((", "((("] {
            let sequence = format!("\x1b{intermediates}{}a\x1b\\b\x18", char::from(last));
            stops_where_the_reader_does(sequence.as_bytes(), &both);
        }
    }
    for mode in (0..=2100_u16).chain([9999, 65535]) {
        let sequence =
            format!("\x1b[?{mode}h\x1b[?{mode}l\x1b[{mode}h\x1b[?7;{mode};{mode}:3;1049l");
        stops_where_the_reader_does(sequence.as_bytes(), &both);
    }
}

const DRAWN: [&[u8]; 40] = [
    b"\x1b[A",
    b"\x1b[0m\x1b[27m\x1b[24m",
    b"\x1b[3A",
    b"\x1b[0A",
    b"\x1b[2:9A",
    b"\x1b[0m",
    b"\x1b[0m\x1b[27m\x1b[24m\x1b[J",
    b"\x1b[m",
    b"\x1b[27m",
    b"\x1b[0m\x1b[27m",
    b"\x1b[24m",
    b"\x1b[m\x1b[27m\x1b[24m",
    b"\x1b[J",
    b"\x1b[0m\x1b[27m\x1b[24m",
    b"\x1b[0J",
    b"\x1b[1J",
    b"\x1b[2J",
    b"\r",
    b"\n",
    b"\x1b[J",
    b"a",
    b"\x1b[?25l",
    b"\x1b[4h",
    b"\x1b]0;t\x07",
    b"\x1b]0;t\x1b\\",
    b"\x1bM",
    b"\x1b[ A",
    b"\x1b[?4m",
    b"\x1b[0;0m",
    b"\x1b[0:9m",
    b"\x1b[H",
    b"\x1b[99m",
    b"\x07",
    b"\x1b[1\n;2A",
    b"\x1b[ J",
    b"\x1b[? h",
    b"\x1bPq\x1b\\",
    b"\x1b[1;2;3;4;5;6;7;8;9;1;2;3;4;5;6;7;8;9;1;2;3;4;5;6;7;8;9;1;2;3;4;5;6;7m",
    b"\xc2\x85",
    b"\x1b[K",
];
const DRAWS: u64 = 20_000;
const PIECES_A_DRAW: u64 = 14;

// zsh's redraw of its prompt, and all that makes or breaks one: the
// pieces in every order a seed gives.
#[test]
fn the_draw_is_found_where_the_reader_finds_it() {
    let mut drawn = 0;
    for seed in 0..DRAWS {
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut bytes = Vec::new();
        for _ in 0..PIECES_A_DRAW {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let pick = usize::try_from((state >> 33_u32) % 40).unwrap_or(0);
            bytes.extend(DRAWN.get(pick).copied().unwrap_or_default());
        }
        let judge = flux_core_judge::stops(&bytes);
        let found_a_draw = |seen: &flux_core_judge::Seen| {
            matches!(seen, flux_core_judge::Seen::ErasedBelow(Some(_)))
        };
        drawn += judge
            .stops
            .iter()
            .flat_map(|(_, seen)| seen)
            .filter(|seen| found_a_draw(seen))
            .count();
        stops_where_the_reader_does(&bytes, &[Cut::Whole, Cut::Each(1), Cut::Each(3)]);
    }
    assert!(
        drawn > 100,
        "the pieces made {drawn} draws: too few to hold anything"
    );
    stops_where_the_reader_does(
        b"prompt\r\n\x1b[A\x1b[2A\x1b[0m\x1b[27m\x1b[24m\x1b[J",
        &every_cut(b"prompt\r\n\x1b[A\x1b[2A\x1b[0m\x1b[27m\x1b[24m\x1b[J"),
    );
}

#[test]
fn an_osc_is_handed_on_whole_or_refused_as_the_reader_does() {
    let both = [Cut::Whole, Cut::Each(1)];
    for end in ENDS {
        for body in OSCS {
            stops_where_the_reader_does(format!("\x1b]{body}{end}\x07\x07").as_bytes(), &both);
        }
        for parts in 13..20_usize {
            let body = vec!["p"; parts].join(";");
            stops_where_the_reader_does(format!("\x1b]{body}{end}").as_bytes(), &both);
        }
    }
    for length in [
        MOST_OSC_BYTES - 3,
        MOST_OSC_BYTES - 2,
        MOST_OSC_BYTES - 1,
        MOST_OSC_BYTES,
    ] {
        let mut bytes = b"\x1b]2;".to_vec();
        bytes.resize(bytes.len() + length, b'x');
        bytes.extend(b"\x07after\x1b]2;a;b\x07");
        stops_where_the_reader_does(&bytes, &[Cut::Whole, Cut::Each(4096)]);
    }
}

const EVERY_CUT_UP_TO: usize = 96;
const INPUTS_IN_THE_CORPUS: usize = 3623;

fn cuts_for(bytes: &[u8]) -> Vec<Cut> {
    if bytes.len() <= EVERY_CUT_UP_TO {
        every_cut(bytes)
    } else {
        vec![
            Cut::Whole,
            Cut::Each(1),
            Cut::Each(3),
            Cut::Each(7),
            Cut::Each(64),
        ]
    }
}

// Ghostty's fuzzer went looking for the corners of a parser. Its
// finds are fed to this one and to `vte`: the same calls, the same
// things found by the machine, the same stops.
#[test]
fn what_ghosttys_fuzzer_found_is_read_as_vte_reads_it() {
    let inputs = flux_core_judge::ghostty_fuzz();
    assert_eq!(inputs.len(), INPUTS_IN_THE_CORPUS);
    for (number, bytes) in inputs.into_iter().enumerate() {
        let wanted = calls(bytes, Cut::Whole);
        let found = flux_core_judge::found(bytes, Cut::Whole);
        let stops = flux_core_judge::stops(bytes);
        for cut in cuts_for(bytes) {
            assert_eq!(
                told(bytes, cut),
                wanted,
                "calls, input {number}, {cut:?}, {bytes:x?}"
            );
            assert_eq!(
                support::finds::found(bytes, cut),
                found,
                "found, input {number}, {cut:?}"
            );
            assert_eq!(
                support::stopped::stopped(bytes, cut),
                stops,
                "stops, input {number}, {cut:?}"
            );
        }
    }
}
