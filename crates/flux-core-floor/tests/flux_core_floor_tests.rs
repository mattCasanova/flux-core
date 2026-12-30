// The scans are throwaway, and still a bench of a wrong scan says
// nothing: each way must count what `vte` counts in the same bytes,
// however a read cuts them.
//
// Clippy counts only what is under `#[cfg(test)]` as test code:
// without it, it refuses these tests and the panics they use.
#![cfg(test)]

use flux_core_floor::{Found, Scan, Way};
use vte::{Params, Parser, Perform};

const READ_SIZES: [usize; 6] = [1, 2, 7, 31, 1024, 65536];
const SEEDS: u64 = 200;
const PIECES_A_SEED: u64 = 300;

#[derive(Default)]
struct Counted(Found);

impl Perform for Counted {
    fn print(&mut self, character: char) {
        if character.is_ascii() {
            self.0.text += 1;
        } else {
            self.0.beyond_ascii += 1;
        }
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' => self.0.line_feeds += 1,
            b'\r' => self.0.carriage_returns += 1,
            _ => self.0.other_controls += 1,
        }
    }

    fn csi_dispatch(&mut self, params: &Params, _: &[u8], _: bool, _: char) {
        self.0.sequences += 1;
        for number in params.iter().flatten() {
            self.0.numbers += usize::from(*number);
        }
    }

    // `vte` ends a title at the escape and then tells of the `\` after
    // it as a sequence of its own. A scan takes the two as the end.
    fn esc_dispatch(&mut self, _: &[u8], _: bool, byte: u8) {
        if byte != b'\\' {
            self.0.sequences += 1;
        }
    }

    fn osc_dispatch(&mut self, _: &[&[u8]], _: bool) {
        self.0.strings += 1;
    }
}

fn by_vte(bytes: &[u8]) -> Found {
    let mut parser = Parser::new();
    let mut counted = Counted::default();
    parser.advance(&mut counted, bytes);
    counted.0
}

fn by_scan(way: Way, bytes: &[u8], read_size: usize) -> Found {
    let mut scan = Scan::new(way);
    for read in bytes.chunks(read_size) {
        scan.read(read);
    }
    scan.found()
}

// A small generator of its own, so the bytes are the same on every
// machine and no crate is needed for them.
struct Seeded(u64);

impl Seeded {
    const fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit
    }
}

// What a terminal mostly reads, in pieces: text short and long, line
// ends, tabs, colors, cursor moves, a title, and the short escapes.
fn written(seed: u64) -> Vec<u8> {
    let mut seeded = Seeded(seed);
    let mut bytes = Vec::new();
    for _ in 0..PIECES_A_SEED {
        match seeded.below(10) {
            0..=3 => {
                let length = if seeded.below(4) == 0 {
                    seeded.below(300)
                } else {
                    seeded.below(12)
                };
                for _ in 0..length {
                    bytes.push(b' ' + u8::try_from(seeded.below(95)).unwrap());
                }
            }
            4 => bytes.extend_from_slice(b"\r\n"),
            5 => bytes.push(b'\t'),
            6 | 7 => {
                bytes.extend_from_slice(b"\x1b[");
                for nth in 0..seeded.below(5) {
                    if nth > 0 {
                        bytes.push(b';');
                    }
                    if seeded.below(5) > 0 {
                        bytes.extend_from_slice(seeded.below(1000).to_string().as_bytes());
                    }
                }
                bytes.push(b"mHKJABCD"[usize::try_from(seeded.below(8)).unwrap()]);
            }
            8 => {
                bytes.extend_from_slice(b"\x1b]0;a title");
                bytes.extend_from_slice(if seeded.below(2) == 0 {
                    b"\x07"
                } else {
                    b"\x1b\\"
                });
            }
            _ => bytes.extend_from_slice(if seeded.below(2) == 0 {
                b"\x1b7"
            } else {
                b"\x1bM"
            }),
        }
    }
    bytes
}

#[test]
fn each_way_counts_what_vte_counts_however_the_bytes_are_cut() {
    for seed in 0..SEEDS {
        let bytes = written(seed);
        let expected = by_vte(&bytes);
        for way in Way::ALL {
            for read_size in READ_SIZES {
                assert_eq!(
                    by_scan(way, &bytes, read_size),
                    expected,
                    "{} at seed {seed}, in reads of {read_size}",
                    way.name()
                );
            }
        }
    }
}

#[test]
fn the_generated_bytes_hold_every_kind_of_thing() {
    let found = by_vte(&written(1));
    assert!(found.text > 0 && found.line_feeds > 0 && found.other_controls > 0);
    assert!(found.sequences > 0 && found.numbers > 0 && found.strings > 0);
}

#[test]
fn a_way_is_found_by_its_name() {
    for way in Way::ALL {
        assert_eq!(Way::named(way.name()), Some(way));
    }
    assert_eq!(Way::named("no such way"), None);
}
