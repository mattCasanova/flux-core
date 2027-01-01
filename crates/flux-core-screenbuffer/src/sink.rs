use flux_core_parser::{
    Charset, CharsetSlot, CursorShape, CursorStyle, LineErase, Look as Change, Mode, PrivateMode,
    Rgb, ScreenErase, Sink, TabClear,
};

use crate::answers::{self, Answer};
use crate::constants::{TITLE_BYTES, TITLES_KEPT};
use crate::controls::{backspace, carriage_return, line_feed, reverse_line_feed, tab};
use crate::erase;
use crate::lines::{insert_lines, scroll_down_from, scroll_up_from};
use crate::modes::Modes;
use crate::moves;
use crate::pen::changed;
use crate::run;
use crate::screenbuffer::{CursorAsked, ScreenBuffer};
use crate::switches;
use crate::write::write;

impl Sink for ScreenBuffer {
    fn character(&mut self, character: char) {
        write(self, character);
    }

    fn ascii(&mut self, run: &[u8]) {
        run::ascii(self, run);
    }

    fn text(&mut self, run: &str) {
        run::text(self, run);
    }

    fn backspace(&mut self) {
        backspace(self);
    }

    fn tab(&mut self, count: u16) {
        tab(self, count);
    }

    fn line_feed(&mut self) {
        line_feed(self);
    }

    fn carriage_return(&mut self) {
        carriage_return(self);
    }

    fn reverse_index(&mut self) {
        reverse_line_feed(self);
    }

    fn shift_charset(&mut self, slot: CharsetSlot) {
        self.in_use = slot_number(slot);
    }

    fn set_charset(&mut self, slot: CharsetSlot, charset: Charset) {
        if let Some(set) = self.cursor.charsets.get_mut(slot_number(slot)) {
            *set = charset;
        }
    }

    fn look(&mut self, look: Change) {
        self.cursor.pen = changed(self.cursor.pen, look);
    }

    fn set_tab_stop(&mut self) {
        if let Some(stop) = self.tabs.get_mut(self.cursor.column) {
            *stop = true;
        }
    }

    fn clear_tabs(&mut self, clear: TabClear) {
        match clear {
            TabClear::Current => {
                if let Some(stop) = self.tabs.get_mut(self.cursor.column) {
                    *stop = false;
                }
            }
            TabClear::All => self.tabs.fill(false),
        }
    }

    fn save_cursor(&mut self) {
        self.saved = self.cursor;
    }

    fn restore_cursor(&mut self) {
        self.cursor = self.saved;
    }

    fn alignment_test(&mut self) {
        erase::alignment_test(self);
    }

    fn go_to(&mut self, row: u16, column: u16) {
        moves::placed(self, usize::from(row), usize::from(column));
    }

    fn go_to_row(&mut self, row: u16) {
        moves::to_row(self, row);
    }

    fn go_to_column(&mut self, column: u16) {
        moves::to_column(self, usize::from(column));
    }

    fn up(&mut self, rows: u16) {
        moves::by_rows(self, -i64::from(rows), None);
    }

    fn down(&mut self, rows: u16) {
        moves::by_rows(self, i64::from(rows), None);
    }

    fn forward(&mut self, columns: u16) {
        moves::forward(self, usize::from(columns));
    }

    fn backward(&mut self, columns: u16) {
        moves::backward(self, usize::from(columns));
    }

    fn down_and_return(&mut self, rows: u16) {
        moves::by_rows(self, i64::from(rows), Some(0));
    }

    fn up_and_return(&mut self, rows: u16) {
        moves::by_rows(self, -i64::from(rows), Some(0));
    }

    fn forward_tabs(&mut self, count: u16) {
        moves::forward_tabs(self, count);
    }

    fn backward_tabs(&mut self, count: u16) {
        moves::backward_tabs(self, count);
    }

    fn insert_blanks(&mut self, count: u16) {
        erase::insert_blanks(self, usize::from(count));
    }

    fn erase_characters(&mut self, count: u16) {
        erase::characters(self, usize::from(count));
    }

    fn delete_characters(&mut self, count: u16) {
        erase::delete_characters(self, usize::from(count));
    }

    fn insert_lines(&mut self, count: u16) {
        insert_lines(self, usize::from(count));
    }

    fn delete_lines(&mut self, count: u16) {
        erase::delete_lines(self, usize::from(count));
    }

    fn scroll_up(&mut self, rows: u16) {
        scroll_up_from(self, self.region.start, usize::from(rows));
    }

    fn scroll_down(&mut self, rows: u16) {
        scroll_down_from(self, self.region.start, usize::from(rows));
    }

    fn erase_line(&mut self, erase: LineErase) {
        erase::line(self, erase);
    }

    fn erase_screen(&mut self, erase: ScreenErase) {
        erase::screen(self, erase);
    }

    fn set_scroll_region(&mut self, top: u16, bottom: Option<u16>) {
        moves::set_region(self, top, bottom);
    }

    fn set_keypad_application(&mut self) {
        self.modes = self.modes.with(Modes::APP_KEYPAD);
    }

    fn unset_keypad_application(&mut self) {
        self.modes = self.modes.without(Modes::APP_KEYPAD);
    }

    fn reset(&mut self) {
        switches::reset(self);
    }

    fn set_mode(&mut self, mode: Mode) {
        switches::mode(self, mode, true);
    }

    fn unset_mode(&mut self, mode: Mode) {
        switches::mode(self, mode, false);
    }

    fn set_private_mode(&mut self, mode: PrivateMode) {
        switches::private_mode(self, mode, true);
    }

    fn unset_private_mode(&mut self, mode: PrivateMode) {
        switches::private_mode(self, mode, false);
    }

    fn identify(&mut self, intermediate: Option<char>) {
        answers::identify(self, intermediate);
    }

    fn device_status(&mut self, asked: u16) {
        answers::device_status(self, asked);
    }

    fn report_mode(&mut self, mode: Mode) {
        answers::mode(self, mode);
    }

    fn report_private_mode(&mut self, mode: PrivateMode) {
        answers::private_mode(self, mode);
    }

    fn report_size_in_pixels(&mut self) {
        self.answers.push(Answer::SizeInPixels);
    }

    fn report_size_in_cells(&mut self) {
        answers::size_in_cells(self);
    }

    fn set_cursor_style(&mut self, style: Option<CursorStyle>) {
        self.cursor_asked = CursorAsked {
            shape: style.map(|style| style.shape),
            blinks: style.map(|style| style.blinking),
        };
    }

    fn set_cursor_shape(&mut self, shape: CursorShape) {
        self.cursor_asked.shape = Some(shape);
    }

    fn set_title(&mut self, title: Option<&str>) {
        // Cut where it is too long, at the end of a character: a
        // program may send a title as long as an OSC may be, and
        // thousands are put by.
        self.titles_set += 1;
        self.title = title.map(|title| {
            let mut kept = TITLE_BYTES.min(title.len());
            while !title.is_char_boundary(kept) {
                kept -= 1;
            }
            title.get(..kept).unwrap_or_default().to_owned()
        });
    }

    fn push_title(&mut self) {
        if self.title_stack.len() >= TITLES_KEPT {
            self.title_stack.remove(0);
        }
        self.title_stack.push(self.title.clone());
    }

    fn pop_title(&mut self) {
        if let Some(title) = self.title_stack.pop() {
            self.titles_set += 1;
            self.title = title;
        }
    }

    fn set_color(&mut self, index: u16, color: Rgb) {
        if let Some(kept) = self.colors.get_mut(usize::from(index)) {
            *kept = Some(color);
        }
    }

    fn ask_color(&mut self, prefix: &str, index: u16, ends_with: &str) {
        self.answers.push(Answer::Color {
            index: usize::from(index),
            prefix: prefix.to_owned(),
            ends_with: ends_with.to_owned(),
        });
    }

    fn reset_color(&mut self, index: u16) {
        if let Some(kept) = self.colors.get_mut(usize::from(index)) {
            *kept = None;
        }
    }
}

pub(crate) const fn slot_number(slot: CharsetSlot) -> usize {
    match slot {
        CharsetSlot::G0 => 0,
        CharsetSlot::G1 => 1,
        CharsetSlot::G2 => 2,
        CharsetSlot::G3 => 3,
    }
}
