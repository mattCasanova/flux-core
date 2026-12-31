use crate::kinds::CharsetSlot;
use crate::numbers::Numbers;
use crate::osc::Osc;
use crate::raw::{Flow, Raw};
use crate::sink::Sink;

// What the machine finds, turned into the calls a screen answers.
// The sequences are steps 4 to 8 of the parser's plan: until each is
// built its sequence is read to its end and makes no call.
pub(crate) struct Layer<'a, S> {
    pub(crate) sink: &'a mut S,
}

impl<S: Sink> Raw for Layer<'_, S> {
    fn ascii(&mut self, run: &[u8]) {
        self.sink.ascii(run);
    }

    fn text(&mut self, run: &str) {
        self.sink.text(run);
    }

    fn character(&mut self, character: char) {
        self.sink.character(character);
    }

    fn control(&mut self, byte: u8) {
        match byte {
            0x07 => self.sink.bell(),
            0x08 => self.sink.backspace(),
            0x09 => self.sink.tab(1),
            0x0A..=0x0C => self.sink.line_feed(),
            0x0D => self.sink.carriage_return(),
            0x0E => self.sink.shift_charset(CharsetSlot::G1),
            0x0F => self.sink.shift_charset(CharsetSlot::G0),
            0x1A => self.sink.substitute(),
            // The rest of C0, and every C1, are known to nobody.
            _ => {}
        }
    }

    fn escape(&mut self, _: &[u8], _: bool, _: u8) -> Flow {
        Flow::On
    }

    fn csi(&mut self, _: &Numbers, _: &[u8], _: bool, _: u8) -> Flow {
        Flow::On
    }

    fn osc(&mut self, _: &Osc<'_>, _: bool) -> Flow {
        Flow::On
    }

    fn string_begins(&mut self, _: &Numbers, _: &[u8], _: bool, _: u8) {}

    fn string_byte(&mut self, _: u8) {}

    fn string_ends(&mut self) {}
}
