use crate::constants::{
    BELL, CSI_OPENS, DELETE, ESCAPE, FIRST_LAST_BYTE, FIRST_PRINTABLE, LAST_LAST_BYTE,
    MOST_INTERMEDIATES, PRIVATE, PRIVATE_MARK,
};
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
    // Every sequence goes by the table, the short way shut: for the
    // tests, which hold the two ways to each other.
    table_only: bool,
}

impl Machine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn table_only() -> Self {
        Self {
            table_only: true,
            ..Self::default()
        }
    }

    // Reads to the end of the bytes, or to just past the byte that
    // ended a sequence `raw` said to stop at. How many bytes were
    // read is handed back.
    pub fn advance<R: Raw>(&mut self, bytes: &[u8], raw: &mut R) -> usize {
        let mut rest = bytes;
        while let Some((first, after)) = rest.split_first() {
            if self.state == table::GROUND {
                let (left, flow) = self.ground(*first, rest, after, raw);
                rest = left;
                if flow == Flow::Stop {
                    break;
                }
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
    ) -> (&'a [u8], Flow) {
        let rest = if !self.kept.is_empty() {
            ground::finish(all, &mut self.kept, raw)
        } else if first == ESCAPE {
            if let Some(done) = self.short_way(after, raw) {
                return done;
            }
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
        };
        (rest, Flow::On)
    }

    // The short way for the commonest sequence: `[`, a `?` or none,
    // digits and `;`, and a last byte. It fills the same numbers the
    // table would and makes the same call. At any other byte, a 33rd
    // number or the read's end it stops where it is and the table
    // goes on from there, in the state the table would be in.
    fn short_way<'a, R: Raw>(
        &mut self,
        after_escape: &'a [u8],
        raw: &mut R,
    ) -> Option<(&'a [u8], Flow)> {
        if self.table_only {
            return None;
        }
        let mut rest = after_escape.strip_prefix(CSI_OPENS)?;
        self.enter(table::CSI_ENTRY);
        let entered = rest.len();
        if let Some(marked) = rest.strip_prefix(PRIVATE_MARK) {
            self.collect(PRIVATE);
            rest = marked;
        }
        while let Some((byte, after)) = rest.split_first() {
            let taken = match *byte {
                b'0'..=b'9' => self.numbers.digit(*byte & 0x0F),
                b';' => self.numbers.number_ends(),
                FIRST_LAST_BYTE..=LAST_LAST_BYTE if self.numbers.number_ends() => {
                    self.state = table::GROUND;
                    let flow = raw.csi(&self.numbers, self.intermediates(), false, *byte);
                    return Some((after, flow));
                }
                _ => false,
            };
            if !taken {
                break;
            }
            rest = after;
        }
        // Any byte taken after the `[` is one the table reads numbers
        // after.
        if rest.len() != entered {
            self.state = table::CSI_NUMBERS;
        }
        Some((rest, Flow::On))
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
