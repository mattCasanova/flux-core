use vte::{Params, Parser, Perform};

use crate::call::Counted;
use crate::cut::{Cut, pieces};

// What `vte`'s machine finds in the bytes, before its layer says
// what any of it means: the core's machine is held to this.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    Character(char),
    Control(u8),
    Escape {
        intermediates: Vec<u8>,
        ignored: bool,
        last: u8,
    },
    Csi {
        numbers: Vec<Vec<u16>>,
        intermediates: Vec<u8>,
        ignored: bool,
        last: u8,
    },
    Osc {
        parts: Vec<Vec<u8>>,
        ended_by_bell: bool,
    },
    StringBegins {
        numbers: Vec<Vec<u16>>,
        intermediates: Vec<u8>,
        ignored: bool,
        last: u8,
    },
    StringByte(u8),
    StringEnds,
}

#[derive(Debug, Default)]
struct Finds(Vec<Found>);

fn numbers(params: &Params) -> Vec<Vec<u16>> {
    params.iter().map(<[u16]>::to_vec).collect()
}

// `vte` hands a last byte over as a `char` it made from the byte.
fn byte(last: char) -> u8 {
    u8::try_from(u32::from(last)).unwrap_or(0)
}

impl Perform for Finds {
    fn print(&mut self, character: char) {
        self.0.push(Found::Character(character));
    }

    fn execute(&mut self, control: u8) {
        self.0.push(Found::Control(control));
    }

    fn hook(&mut self, params: &Params, intermediates: &[u8], ignored: bool, last: char) {
        self.0.push(Found::StringBegins {
            numbers: numbers(params),
            intermediates: intermediates.to_vec(),
            ignored,
            last: byte(last),
        });
    }

    fn put(&mut self, data: u8) {
        self.0.push(Found::StringByte(data));
    }

    fn unhook(&mut self) {
        self.0.push(Found::StringEnds);
    }

    fn osc_dispatch(&mut self, params: &[&[u8]], ended_by_bell: bool) {
        let parts = params.iter().map(|part| part.to_vec()).collect();
        self.0.push(Found::Osc {
            parts,
            ended_by_bell,
        });
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignored: bool, last: char) {
        self.0.push(Found::Csi {
            numbers: numbers(params),
            intermediates: intermediates.to_vec(),
            ignored,
            last: byte(last),
        });
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], ignored: bool, last: u8) {
        self.0.push(Found::Escape {
            intermediates: intermediates.to_vec(),
            ignored,
            last,
        });
    }
}

#[must_use]
pub fn found(bytes: &[u8], cut: Cut) -> Vec<Found> {
    let mut machine = Parser::new();
    let mut finds = Finds::default();
    for read in pieces(bytes, cut) {
        machine.advance(&mut finds, read);
    }
    finds.0
}

// `vte`'s machine with no layer over it, and a keeper that only
// counts: a character for each one printed, a call for each other
// thing found. The bench times the core's machine against this.
#[derive(Default)]
pub struct OldMachine(Parser);

impl std::fmt::Debug for OldMachine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OldMachine")
    }
}

impl OldMachine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(&mut self, bytes: &[u8], tally: &mut Tally) {
        self.0.advance(tally, bytes);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Tally(pub Counted);

impl Perform for Tally {
    fn print(&mut self, _: char) {
        self.0.characters += 1;
    }

    fn execute(&mut self, _: u8) {
        self.0.calls += 1;
    }

    fn hook(&mut self, _: &Params, _: &[u8], _: bool, _: char) {
        self.0.calls += 1;
    }

    fn put(&mut self, _: u8) {
        self.0.calls += 1;
    }

    fn unhook(&mut self) {
        self.0.calls += 1;
    }

    fn osc_dispatch(&mut self, _: &[&[u8]], _: bool) {
        self.0.calls += 1;
    }

    fn csi_dispatch(&mut self, _: &Params, _: &[u8], _: bool, _: char) {
        self.0.calls += 1;
    }

    fn esc_dispatch(&mut self, _: &[u8], _: bool, _: u8) {
        self.0.calls += 1;
    }
}
