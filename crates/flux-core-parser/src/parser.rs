use crate::constants::{DELETE, ESCAPE, FIRST_PRINTABLE};
use crate::ground;
use crate::kept::Kept;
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
#[derive(Clone, Copy, Debug, Default)]
pub struct Parser {
    kept: Kept,
}

impl Parser {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next<S: Sink>(&mut self, bytes: &[u8], sink: &mut S) -> Step {
        let mut rest = bytes;
        while let Some((first, after)) = rest.split_first() {
            rest = if !self.kept.is_empty() {
                ground::finish(rest, &mut self.kept, sink)
            } else if *first == ESCAPE {
                // Sequences are step 3 of the parser's plan.
                after
            } else if *first == DELETE {
                sink.character(char::from(DELETE));
                after
            } else if *first < FIRST_PRINTABLE {
                ground::control(*first, sink);
                after
            } else {
                ground::printable(rest, &mut self.kept, sink)
            };
        }
        Step { read: bytes.len() }
    }
}
