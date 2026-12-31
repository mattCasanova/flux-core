use std::time::Duration;

use vte::ansi::{Handler, Processor, Timeout};

use crate::call::{Call, Counted, Written};
use crate::cut::{Cut, pieces};
use crate::heard::Heard;

// `vte` holds a batch's bytes back (mode 2026) until a timer fires.
// Flux sets it up with one that never does, and so does this.
#[derive(Clone, Copy, Debug, Default)]
pub struct NeverHolds;

impl Timeout for NeverHolds {
    fn set_timeout(&mut self, _: Duration) {}

    fn clear_timeout(&mut self) {}

    fn pending_timeout(&self) -> bool {
        false
    }
}

// `vte` and its layer, as Flux runs them today.
#[derive(Default)]
pub struct Old(Processor<NeverHolds>);

impl std::fmt::Debug for Old {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Old")
    }
}

impl Old {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read<H: Handler>(&mut self, bytes: &[u8], heard: &mut H) {
        self.0.advance(heard, bytes);
    }
}

#[must_use]
pub fn calls(bytes: &[u8], cut: Cut) -> Vec<Call> {
    let mut old = Old::new();
    let mut heard = Heard(Written::default());
    for read in pieces(bytes, cut) {
        old.read(read, &mut heard);
    }
    heard.0.calls
}

#[must_use]
pub fn counted(bytes: &[u8], cut: Cut) -> Counted {
    let mut old = Old::new();
    let mut heard = Heard(Counted::default());
    for read in pieces(bytes, cut) {
        old.read(read, &mut heard);
    }
    heard.0
}
