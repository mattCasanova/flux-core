use vte::{Params, Parser, Perform};

use crate::constants::{OSC_MOST, OSC_PARTS_KEPT, ZSH_DRAWS_AFTER};

// A stand-in for Flux's own reader, the thing that says where a feed
// must stop and what was found there. It is written from the plan's
// account of that reader (`parser-spec.md`, section 8), over `vte`'s
// machine as that reader is, and the core's parser is held to it: the
// same things found, after the same byte. Flux's own test against its
// real reader is the one that counts; this one fails sooner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    Osc {
        payload: Vec<u8>,
        ended_by_bell: bool,
    },
    OscTooLong,
    OscTooManyParts,
    ClearedScreen,
    ClearedScrollback,
    Reset,
    ScreenAsked,
    BatchBegan,
    BatchEnded,
    MayAnswer,
    PushesRows(u16),
    PushesScreen,
    PushesCharacters(u16),
    // The draw, as rows gone up and whether under a line.
    ErasedBelow(Option<(usize, bool)>),
    Up,
    AskedItsName,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stops {
    // How many bytes had been read at each stop, and what was found.
    pub stops: Vec<(usize, Vec<Seen>)>,
    pub rang: u64,
}

#[derive(Default)]
struct Notes {
    seen: Vec<Seen>,
    rang: u64,
    up: usize,
    under_a_line: bool,
    looks: usize,
}

fn first(params: &Params) -> u16 {
    params
        .iter()
        .next()
        .and_then(|param| param.first().copied())
        .unwrap_or(0)
}

impl Notes {
    const fn wrote(&mut self) {
        self.up = 0;
        self.under_a_line = false;
        self.looks = 0;
    }

    fn mode(&mut self, mode: u16, set: bool) {
        match mode {
            47 | 1047 | 1049 => self.seen.push(Seen::ScreenAsked),
            2026 if set => self.seen.push(Seen::BatchBegan),
            2026 => self.seen.push(Seen::BatchEnded),
            3 => self.seen.push(Seen::ClearedScreen),
            _ => {}
        }
    }

    fn look(&mut self, params: &Params) {
        let all: Vec<&[u16]> = params.iter().collect();
        let is = |place: usize| {
            ZSH_DRAWS_AFTER
                .get(place)
                .is_some_and(|wanted| all == [&[*wanted][..]])
        };
        self.looks = if is(self.looks) {
            self.looks + 1
        } else {
            usize::from(is(0))
        };
    }

    fn erase(&mut self, params: &Params) {
        match first(params) {
            0 => {
                let draw =
                    (self.looks == ZSH_DRAWS_AFTER.len()).then_some((self.up, self.under_a_line));
                self.seen.push(Seen::ErasedBelow(draw));
                self.wrote();
            }
            2 => self.seen.extend([Seen::ClearedScreen, Seen::PushesScreen]),
            3 => self.seen.push(Seen::ClearedScrollback),
            _ => {}
        }
    }
}

impl Perform for Notes {
    fn print(&mut self, _: char) {
        self.wrote();
    }

    fn execute(&mut self, byte: u8) {
        if byte == b'\r' {
            self.looks = 0;
        } else {
            self.wrote();
            self.under_a_line = byte == b'\n';
        }
        if byte == 0x07 {
            self.rang = self.rang.saturating_add(1);
        }
    }

    fn osc_dispatch(&mut self, parts: &[&[u8]], ended_by_bell: bool) {
        self.looks = 0;
        let length =
            parts.iter().map(|part| part.len()).sum::<usize>() + parts.len().saturating_sub(1);
        self.seen.push(if parts.len() >= OSC_PARTS_KEPT {
            Seen::OscTooManyParts
        } else if length > OSC_MOST {
            Seen::OscTooLong
        } else {
            Seen::Osc {
                payload: parts.join(&b';'),
                ended_by_bell,
            }
        });
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignored: bool, last: char) {
        if ignored {
            return;
        }
        if !matches!(last, 'A' | 'm' | 'J' | 'h' | 'l') {
            self.wrote();
        }
        let count = first(params).max(1);
        match (last, intermediates) {
            ('A', []) => {
                self.looks = 0;
                self.up += usize::from(count);
                self.seen.push(Seen::Up);
            }
            ('m', []) => self.look(params),
            ('J', []) => self.erase(params),
            ('S' | 'M', []) => self.seen.push(Seen::PushesRows(count)),
            ('b', []) => self.seen.push(Seen::PushesCharacters(count)),
            ('h' | 'l', [b'?']) => {
                self.looks = 0;
                for mode in params.iter().filter_map(|param| param.first().copied()) {
                    self.mode(mode, last == 'h');
                }
            }
            ('q', [b'>']) if first(params) == 0 => self.seen.push(Seen::AskedItsName),
            ('c' | 'n' | 'p' | 't' | 'u', _) => self.seen.push(Seen::MayAnswer),
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], _: bool, last: u8) {
        if last != b'\\' {
            self.wrote();
        }
        match (last, intermediates) {
            (b'c', []) => self.seen.push(Seen::Reset),
            (b'Z', []) => self.seen.push(Seen::MayAnswer),
            _ => {}
        }
    }

    fn terminated(&self) -> bool {
        !self.seen.is_empty()
    }
}

// The stand-in as a reader fed a piece at a time, for the bench: Flux
// today runs its reader over the bytes to the next stop, then `vte`
// over the same bytes, and that pair is the line to beat.
#[derive(Default)]
pub struct Reader {
    machine: Parser,
    notes: Notes,
}

impl std::fmt::Debug for Reader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Reader")
    }
}

impl Reader {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // Reads to just past the next stop, or to the end, and says how
    // far that was. What was found is dropped: the bench has nobody
    // to tell.
    pub fn read(&mut self, bytes: &[u8]) -> usize {
        let read = self
            .machine
            .advance_until_terminated(&mut self.notes, bytes);
        self.notes.seen.clear();
        read
    }
}

#[must_use]
pub fn stops(bytes: &[u8]) -> Stops {
    let mut reader = Reader::new();
    let mut stops = Vec::new();
    let mut at = 0;
    while let Some(rest) = bytes.get(at..).filter(|rest| !rest.is_empty()) {
        at += reader
            .machine
            .advance_until_terminated(&mut reader.notes, rest);
        if !reader.notes.seen.is_empty() {
            stops.push((at, core::mem::take(&mut reader.notes.seen)));
        }
    }
    Stops {
        stops,
        rang: reader.notes.rang,
    }
}
