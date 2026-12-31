use flux_core_parser::{
    Charset, CharsetSlot, LineErase, Look as Change, ScreenErase, Sink, TabClear,
};

use crate::controls::{backspace, carriage_return, line_feed, reverse_line_feed, tab};
use crate::erase;
use crate::lines::{insert_lines, scroll_down_from, scroll_up_from};
use crate::moves;
use crate::pen::changed;
use crate::run;
use crate::screen::{Screen, slot_number};
use crate::write::write;

impl Sink for Screen {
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
        moves::go_to(self, i64::from(row), usize::from(column));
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
}
