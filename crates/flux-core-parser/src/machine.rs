use crate::constants::{BELL, DELETE, ESCAPE, FIRST_PRINTABLE, MOST_INTERMEDIATES};
use crate::ground;
use crate::kept::Kept;
use crate::numbers::Numbers;
use crate::osc::{Osc, OscSoFar};
use crate::raw::{Flow, Raw};
use crate::table;

// The machine under the parser: bytes in, and out of it text,
// controls and sequences with their numbers, with nothing said of
// what any of them means. It keeps its place across reads, so the
// bytes may be cut anywhere.
#[derive(Clone, Debug, Default)]
pub struct Machine {
    state: u8,
    kept: Kept,
    numbers: Numbers,
    intermediates: [u8; MOST_INTERMEDIATES],
    intermediates_held: usize,
    // More numbers or intermediates came than are kept: the sequence
    // is read to its end and marked as one to ignore.
    ignored: bool,
    osc: OscSoFar,
}

impl Machine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // Reads to the end of the bytes, or to just past the byte that
    // ended a sequence `raw` said to stop at. How many bytes were
    // read is handed back.
    pub fn advance<R: Raw>(&mut self, bytes: &[u8], raw: &mut R) -> usize {
        let mut rest = bytes;
        while let Some((first, after)) = rest.split_first() {
            if self.state == table::GROUND {
                rest = self.ground(*first, rest, after, raw);
            } else {
                rest = after;
                if self.step(*first, raw) == Flow::Stop {
                    break;
                }
            }
        }
        bytes.len() - rest.len()
    }

    fn ground<'a, R: Raw>(
        &mut self,
        first: u8,
        all: &'a [u8],
        after: &'a [u8],
        raw: &mut R,
    ) -> &'a [u8] {
        if !self.kept.is_empty() {
            ground::finish(all, &mut self.kept, raw)
        } else if first == ESCAPE {
            self.enter(table::ESCAPE);
            after
        } else if first == DELETE {
            raw.character(char::from(DELETE));
            after
        } else if first < FIRST_PRINTABLE {
            raw.control(first);
            after
        } else {
            ground::printable(all, &mut self.kept, raw)
        }
    }

    pub(crate) const fn numbers(&self) -> &Numbers {
        &self.numbers
    }

    pub(crate) fn osc(&self) -> Osc<'_> {
        self.osc.whole()
    }

    pub(crate) fn intermediates(&self) -> &[u8] {
        self.intermediates
            .get(..self.intermediates_held)
            .unwrap_or_default()
    }

    fn collect(&mut self, byte: u8) {
        if let Some(slot) = self.intermediates.get_mut(self.intermediates_held) {
            *slot = byte;
            self.intermediates_held += 1;
        } else {
            self.ignored = true;
        }
    }

    fn enter(&mut self, state: u8) {
        match state {
            table::ESCAPE | table::CSI_ENTRY | table::STRING_ENTRY => {
                self.numbers.clear();
                self.intermediates_held = 0;
                self.ignored = false;
            }
            table::OSC if self.state != table::OSC => self.osc.clear(),
            _ => {}
        }
        self.state = state;
    }

    fn step<R: Raw>(&mut self, byte: u8, raw: &mut R) -> Flow {
        let (does, next) = table::step(self.state, byte);
        let mut flow = Flow::On;
        match does {
            table::CONTROL => raw.control(byte),
            table::COLLECT => self.collect(byte),
            table::ADD_DIGIT => self.ignored |= !self.numbers.digit(byte & 0x0F),
            table::SUB_NUMBER => self.ignored |= !self.numbers.sub_number(),
            table::NUMBER_ENDS => self.ignored |= !self.numbers.number_ends(),
            table::ESCAPE_DONE => flow = raw.escape(self.intermediates(), self.ignored, byte),
            table::CSI_DONE => {
                self.ignored |= !self.numbers.number_ends();
                flow = raw.csi(&self.numbers, self.intermediates(), self.ignored, byte);
            }
            table::STRING_BEGINS => {
                self.ignored |= !self.numbers.number_ends();
                raw.string_begins(&self.numbers, self.intermediates(), self.ignored, byte);
            }
            table::STRING_BYTE => raw.string_byte(byte),
            table::STRING_ENDS => raw.string_ends(),
            table::STRING_ENDS_CONTROL => {
                raw.string_ends();
                raw.control(byte);
            }
            table::OSC_BYTE => self.osc.byte(byte),
            table::OSC_PART => self.osc.between_parts(),
            table::OSC_ENDS | table::OSC_ENDS_CONTROL => {
                self.osc.part_ends();
                flow = raw.osc(&self.osc.whole(), byte == BELL);
                if does == table::OSC_ENDS_CONTROL {
                    raw.control(byte);
                }
            }
            _ => {}
        }
        self.enter(next);
        flow
    }
}
