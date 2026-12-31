use crate::constants::{BELL, CARRIAGE_RETURN};
use crate::csi;
use crate::draw::ZshDraw;
use crate::esc;
use crate::found::Found;
use crate::kinds::CharsetSlot;
use crate::numbers::Numbers;
use crate::osc::Osc;
use crate::raw::{Flow, Raw};
use crate::sgr;
use crate::sink::Sink;
use crate::stops;

// The one sequence read and not yet applied.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Held {
    Escape {
        last: u8,
    },
    Csi {
        last: u8,
    },
    // A cancel that ended the OSC is a control in its own right, and
    // is run after the OSC is applied.
    Osc {
        ended_by_bell: bool,
        then: Option<u8>,
    },
}

// What the parser keeps beside the machine's own state.
#[derive(Clone, Debug, Default)]
pub(crate) struct Kept {
    // The last character printed, for a repeat (`CSI … b`). Nothing
    // clears it: not a sequence, not a full reset.
    pub(crate) last_printed: Option<char>,
    pub(crate) draw: ZshDraw,
    // Bells are counted and not found: a run of text is read whole
    // and stops at no byte in it, so a bell has no moment to be told
    // at. One that ends an OSC rings nothing.
    pub(crate) rang: u64,
    pub(crate) found: Vec<Found>,
    pub(crate) held: Option<Held>,
}

// What the machine finds, turned into the calls a screen answers,
// or held where the caller must act first. A string of data (DCS)
// means nothing to it: each is read to its end and makes no call.
pub(crate) struct Layer<'a, S> {
    pub(crate) sink: &'a mut S,
    pub(crate) kept: &'a mut Kept,
}

pub(crate) fn control<S: Sink>(sink: &mut S, byte: u8) {
    match byte {
        0x07 => sink.bell(),
        0x08 => sink.backspace(),
        0x09 => sink.tab(1),
        0x0A..=0x0C => sink.line_feed(),
        0x0D => sink.carriage_return(),
        0x0E => sink.shift_charset(CharsetSlot::G1),
        0x0F => sink.shift_charset(CharsetSlot::G0),
        0x1A => sink.substitute(),
        // The rest of C0, and every C1, are known to nobody.
        _ => {}
    }
}

impl<S> Layer<'_, S> {
    const fn stop_if_found(&mut self, held: Held) -> Flow {
        if self.kept.found.is_empty() {
            return Flow::On;
        }
        self.kept.held = Some(held);
        Flow::Stop
    }
}

impl<S: Sink> Raw for Layer<'_, S> {
    fn ascii(&mut self, run: &[u8]) {
        self.sink.ascii(run);
        self.kept.draw.wrote();
        if let Some(byte) = run.last() {
            self.kept.last_printed = Some(char::from(*byte));
        }
    }

    fn text(&mut self, run: &str) {
        self.sink.text(run);
        self.kept.draw.wrote();
        if let Some(character) = run.chars().next_back() {
            self.kept.last_printed = Some(character);
        }
    }

    fn character(&mut self, character: char) {
        self.sink.character(character);
        self.kept.draw.wrote();
        self.kept.last_printed = Some(character);
    }

    fn control(&mut self, byte: u8) {
        if byte == CARRIAGE_RETURN {
            self.kept.draw.stayed_on_its_row();
        } else {
            self.kept.draw.did(byte);
        }
        if byte == BELL {
            self.kept.rang = self.kept.rang.saturating_add(1);
        }
        if let Some(Held::Osc { then, .. }) = &mut self.kept.held {
            *then = Some(byte);
        } else {
            control(self.sink, byte);
        }
    }

    // An escape with more intermediates than are kept is not marked
    // out: none with two is known, so it makes no call as it is.
    fn escape(&mut self, intermediates: &[u8], _: bool, last: u8) -> Flow {
        stops::escape(
            &mut self.kept.found,
            &mut self.kept.draw,
            intermediates,
            last,
        );
        let flow = self.stop_if_found(Held::Escape { last });
        if flow == Flow::On {
            esc::escape(self.sink, intermediates, last);
        }
        flow
    }

    // One with more numbers or intermediates than are kept makes no
    // call, and nothing is found in it.
    fn csi(&mut self, numbers: &Numbers, intermediates: &[u8], ignored: bool, last: u8) -> Flow {
        if ignored {
            return Flow::On;
        }
        // The commonest CSI by far, and never a stop: it goes by
        // neither table.
        if last == b'm' && intermediates.is_empty() {
            self.kept.draw.set_a_look(numbers);
            sgr::looks(self.sink, numbers);
            return Flow::On;
        }
        stops::csi(
            &mut self.kept.found,
            &mut self.kept.draw,
            numbers,
            intermediates,
            last,
        );
        let flow = self.stop_if_found(Held::Csi { last });
        if flow == Flow::On {
            csi::csi(
                self.sink,
                self.kept.last_printed,
                numbers,
                intermediates,
                last,
            );
        }
        flow
    }

    fn osc(&mut self, osc: &Osc<'_>, ended_by_bell: bool) -> Flow {
        stops::osc(
            &mut self.kept.found,
            &mut self.kept.draw,
            osc,
            ended_by_bell,
        );
        self.stop_if_found(Held::Osc {
            ended_by_bell,
            then: None,
        })
    }

    fn string_begins(&mut self, _: &Numbers, _: &[u8], _: bool, _: u8) {}

    fn string_byte(&mut self, _: u8) {}

    fn string_ends(&mut self) {}
}
