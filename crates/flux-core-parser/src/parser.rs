use crate::csi;
use crate::esc;
use crate::found::Found;
use crate::layer::{self, Held, Kept, Layer};
use crate::machine::Machine;
use crate::osc::Osc;
use crate::osc_calls;
use crate::sink::Sink;

// How far `next` read, and whether it stopped there for something
// found. At a stop every byte before the last one read is applied,
// a control inside the sequence too: only the sequence's own work is
// held, until `apply`.
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub read: usize,
    pub stopped: bool,
}

// `next` was called with a stop not yet applied. Nothing was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unapplied;

// Reads what a program wrote, each byte once. It is a stepper: `next`
// reads as far as the next thing its caller must act on, or to the
// end of the bytes, and tells the sink of all that came before. The
// bytes may be cut into reads at any place: what is told is the same.
#[derive(Clone, Debug, Default)]
pub struct Parser {
    machine: Machine,
    kept: Kept,
}

impl Parser {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // A parser with the short way for a CSI shut, so that the tests
    // can hold the short way and the table to each other.
    #[must_use]
    pub fn table_only() -> Self {
        Self {
            machine: Machine::table_only(),
            kept: Kept::default(),
        }
    }

    // # Errors
    //
    // `Unapplied` where the last stop was never applied: until it
    // is, nothing may reach the sink but by `apply`.
    pub fn next<S: Sink>(&mut self, bytes: &[u8], sink: &mut S) -> Result<Step, Unapplied> {
        if self.kept.held.is_some() {
            return Err(Unapplied);
        }
        self.kept.found.clear();
        let read = self.machine.advance(
            bytes,
            &mut Layer {
                sink,
                kept: &mut self.kept,
            },
        );
        Ok(Step {
            read,
            stopped: self.kept.held.is_some(),
        })
    }

    // What the last `next` stopped for, in the order it was found.
    #[must_use]
    pub fn found(&self) -> &[Found] {
        &self.kept.found
    }

    // The OSC a stop was for, until the next `next`.
    #[must_use]
    pub fn osc(&self) -> Osc<'_> {
        self.machine.osc()
    }

    // The sequence the last `next` stopped at, done. The caller may
    // wait as long as it must before this; with no stop it does
    // nothing.
    pub fn apply<S: Sink>(&mut self, sink: &mut S) {
        let Some(held) = self.kept.held.take() else {
            return;
        };
        let machine = &self.machine;
        match held {
            Held::Escape { last } => esc::escape(sink, machine.intermediates(), last),
            Held::Csi { last } => {
                csi::csi(
                    sink,
                    self.kept.last_printed,
                    machine.numbers(),
                    machine.intermediates(),
                    last,
                );
            }
            Held::Osc {
                ended_by_bell,
                then,
            } => {
                let osc = machine.osc();
                if !osc.is_too_long() {
                    osc_calls::osc(sink, &osc, ended_by_bell);
                }
                if let Some(byte) = then {
                    layer::control(sink, byte);
                }
            }
        }
    }

    // Every byte read and applied, for a caller with nothing to do at
    // a stop.
    pub fn all<S: Sink>(&mut self, bytes: &[u8], sink: &mut S) {
        self.apply(sink);
        let mut rest = bytes;
        while !rest.is_empty() {
            let read = self.machine.advance(
                rest,
                &mut Layer {
                    sink,
                    kept: &mut self.kept,
                },
            );
            if self.kept.held.is_some() {
                self.kept.found.clear();
                self.apply(sink);
            }
            rest = rest.get(read..).unwrap_or_default();
        }
    }

    // How many bells have rung since the parser was made.
    #[must_use]
    pub const fn rang(&self) -> u64 {
        self.kept.rang
    }
}
