use crate::csi;
use crate::esc;
use crate::kinds::CharsetSlot;
use crate::numbers::Numbers;
use crate::osc::Osc;
use crate::osc_calls;
use crate::raw::{Flow, Raw};
use crate::sink::Sink;

// What the machine finds, turned into the calls a screen answers.
// A string of data (DCS) means nothing to it: each is read to its end
// and makes no call.
pub(crate) struct Layer<'a, S> {
    pub(crate) sink: &'a mut S,
    // The last character printed, for a repeat (`CSI … b`). Nothing
    // clears it: not a sequence, not a full reset.
    pub(crate) last_printed: &'a mut Option<char>,
}

impl<S: Sink> Raw for Layer<'_, S> {
    fn ascii(&mut self, run: &[u8]) {
        self.sink.ascii(run);
        if let Some(byte) = run.last() {
            *self.last_printed = Some(char::from(*byte));
        }
    }

    fn text(&mut self, run: &str) {
        self.sink.text(run);
        if let Some(character) = run.chars().next_back() {
            *self.last_printed = Some(character);
        }
    }

    fn character(&mut self, character: char) {
        self.sink.character(character);
        *self.last_printed = Some(character);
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

    // An escape with more intermediates than are kept is not marked
    // out: none with two is known, so it makes no call as it is.
    fn escape(&mut self, intermediates: &[u8], _: bool, last: u8) -> Flow {
        esc::escape(self.sink, intermediates, last);
        Flow::On
    }

    // One with more numbers or intermediates than are kept makes no
    // call.
    fn csi(&mut self, numbers: &Numbers, intermediates: &[u8], ignored: bool, last: u8) -> Flow {
        if !ignored {
            csi::csi(self.sink, *self.last_printed, numbers, intermediates, last);
        }
        Flow::On
    }

    fn osc(&mut self, osc: &Osc<'_>, ended_by_bell: bool) -> Flow {
        osc_calls::osc(self.sink, osc, ended_by_bell);
        Flow::On
    }

    fn string_begins(&mut self, _: &Numbers, _: &[u8], _: bool, _: u8) {}

    fn string_byte(&mut self, _: u8) {}

    fn string_ends(&mut self) {}
}
