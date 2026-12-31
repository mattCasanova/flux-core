use crate::layer::Layer;
use crate::machine::Machine;
use crate::sink::Sink;

// How far `next` read. From step 9 of the parser's plan it also says
// what was found there that the caller must act on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub read: usize,
}

// Reads what a program wrote, each byte once. It is a stepper: `next`
// reads as far as the next thing its caller must act on, or to the
// end of the bytes, and tells the sink of all that came before. The
// bytes may be cut into reads at any place: what is told is the same.
#[derive(Clone, Debug, Default)]
pub struct Parser {
    machine: Machine,
    last_printed: Option<char>,
}

impl Parser {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next<S: Sink>(&mut self, bytes: &[u8], sink: &mut S) -> Step {
        let mut layer = Layer {
            sink,
            last_printed: &mut self.last_printed,
        };
        Step {
            read: self.machine.advance(bytes, &mut layer),
        }
    }
}
