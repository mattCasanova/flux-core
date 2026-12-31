use crate::kinds::{
    Charset, CharsetSlot, CursorShape, CursorStyle, KeyboardApply, KeyboardModes, LineErase, Link,
    ModifyOtherKeys, ScreenErase, TabClear, TextPath, TextUpdate,
};
use crate::look::{Look, Rgb};
use crate::mode::{Mode, PrivateMode};

// What the parser calls as it reads: a screen, or anything that
// stands in for one. Every call does nothing unless it is taken up,
// so a sink says only what it cares to hear.
//
// Text comes three ways. A sink that takes up `character` alone
// hears every character, one at a time, in order. One that can write
// a stretch at once takes up `ascii` and `text` as well.
pub trait Sink {
    fn character(&mut self, _character: char) {}

    // A stretch of printable ASCII, 0x20 to 0x7E, as the program
    // wrote it. No set of characters has been mapped: that is the
    // screen's work.
    fn ascii(&mut self, run: &[u8]) {
        for &byte in run {
            self.character(char::from(byte));
        }
    }

    fn text(&mut self, run: &str) {
        for character in run.chars() {
            self.character(character);
        }
    }

    // The last character printed, again (`CSI … b`).
    fn repeat(&mut self, character: char, times: u16) {
        for _ in 0..times {
            self.character(character);
        }
    }

    fn bell(&mut self) {}
    fn backspace(&mut self) {}
    fn tab(&mut self, _count: u16) {}
    fn line_feed(&mut self) {}
    fn carriage_return(&mut self) {}
    fn substitute(&mut self) {}
    fn shift_charset(&mut self, _slot: CharsetSlot) {}
    fn set_charset(&mut self, _slot: CharsetSlot, _charset: Charset) {}

    fn reverse_index(&mut self) {}
    fn set_tab_stop(&mut self) {}
    fn save_cursor(&mut self) {}
    fn restore_cursor(&mut self) {}
    fn alignment_test(&mut self) {}
    fn set_keypad_application(&mut self) {}
    fn unset_keypad_application(&mut self) {}
    fn reset(&mut self) {}

    // Rows and columns count from nought.
    fn go_to(&mut self, _row: u16, _column: u16) {}
    fn go_to_row(&mut self, _row: u16) {}
    fn go_to_column(&mut self, _column: u16) {}
    fn up(&mut self, _rows: u16) {}
    fn down(&mut self, _rows: u16) {}
    fn forward(&mut self, _columns: u16) {}
    fn backward(&mut self, _columns: u16) {}
    fn down_and_return(&mut self, _rows: u16) {}
    fn up_and_return(&mut self, _rows: u16) {}
    fn forward_tabs(&mut self, _count: u16) {}
    fn backward_tabs(&mut self, _count: u16) {}

    fn insert_blanks(&mut self, _count: u16) {}
    fn erase_characters(&mut self, _count: u16) {}
    fn delete_characters(&mut self, _count: u16) {}
    fn insert_lines(&mut self, _count: u16) {}
    fn delete_lines(&mut self, _count: u16) {}
    fn scroll_up(&mut self, _rows: u16) {}
    fn scroll_down(&mut self, _rows: u16) {}
    fn erase_line(&mut self, _erase: LineErase) {}
    fn erase_screen(&mut self, _erase: ScreenErase) {}
    fn clear_tabs(&mut self, _clear: TabClear) {}
    fn set_tabs(&mut self, _interval: u16) {}
    // The top counts from one, as the program wrote it; no bottom is
    // the screen's last row.
    fn set_scroll_region(&mut self, _top: u16, _bottom: Option<u16>) {}

    fn look(&mut self, _look: Look) {}
    fn set_mode(&mut self, _mode: Mode) {}
    fn unset_mode(&mut self, _mode: Mode) {}
    fn set_private_mode(&mut self, _mode: PrivateMode) {}
    fn unset_private_mode(&mut self, _mode: PrivateMode) {}

    // What a program asks, and a screen answers.
    fn identify(&mut self, _intermediate: Option<char>) {}
    fn device_status(&mut self, _asked: u16) {}
    fn report_mode(&mut self, _mode: Mode) {}
    fn report_private_mode(&mut self, _mode: PrivateMode) {}
    fn report_size_in_pixels(&mut self) {}
    fn report_size_in_cells(&mut self) {}
    fn report_keyboard_modes(&mut self) {}
    fn report_modify_other_keys(&mut self) {}

    fn set_cursor_style(&mut self, _style: Option<CursorStyle>) {}
    fn set_cursor_shape(&mut self, _shape: CursorShape) {}
    fn push_keyboard_modes(&mut self, _modes: KeyboardModes) {}
    fn pop_keyboard_modes(&mut self, _count: u16) {}
    fn set_keyboard_modes(&mut self, _modes: KeyboardModes, _apply: KeyboardApply) {}
    fn set_modify_other_keys(&mut self, _mode: ModifyOtherKeys) {}
    fn set_text_path(&mut self, _path: TextPath, _update: TextUpdate) {}

    // From an OSC. `ends_with` is how the program ended its question,
    // so that the answer ends the same way.
    fn set_title(&mut self, _title: Option<&str>) {}
    fn push_title(&mut self) {}
    fn pop_title(&mut self) {}
    fn set_color(&mut self, _index: u16, _color: Rgb) {}
    fn ask_color(&mut self, _prefix: &str, _index: u16, _ends_with: &str) {}
    fn reset_color(&mut self, _index: u16) {}
    fn set_link(&mut self, _link: Option<Link<'_>>) {}
    // The pointer's shape by the name the program gave (OSC 22). The
    // parser knows no list of names.
    fn set_pointer(&mut self, _name: &str) {}
    fn clipboard_store(&mut self, _clipboard: u8, _base64: &[u8]) {}
    fn clipboard_load(&mut self, _clipboard: u8, _ends_with: &str) {}
}
