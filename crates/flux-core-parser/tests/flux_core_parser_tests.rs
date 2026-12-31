// The core's parser held to `vte`'s on the same bytes: the same
// calls, in the same order, however the bytes are cut into reads.
//
// Clippy counts only what is under `#[cfg(test)]` as test code:
// without it, it refuses these tests and the panics they use.
#![cfg(test)]

mod support;

use std::collections::BTreeSet;

use flux_core_judge::{CALLS, Call};
use flux_core_parser::{
    Charset, CharsetSlot, Color, CursorShape, KeyboardApply, KeyboardModes, LineErase, Look, Mode,
    ModifyOtherKeys, Named, PrivateMode, Rgb, ScreenErase, Sink, TabClear, TextPath, TextUpdate,
};
use support::Told;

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
