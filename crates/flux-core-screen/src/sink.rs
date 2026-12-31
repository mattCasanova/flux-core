use flux_core_parser::{Charset, CharsetSlot, Look as Change, Sink};

use crate::controls::{backspace, carriage_return, line_feed, reverse_line_feed, tab};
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
}
