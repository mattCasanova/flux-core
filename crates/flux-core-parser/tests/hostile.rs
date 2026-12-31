#![cfg(test)]

// Bytes meant to break the parser: made at random and leaning on the
// bytes a sequence is built from, and each thing the parser keeps
// fed past its most. Nothing is asked but that it reads them to the
// end, keeps no more than it says it keeps, and agrees with `vte`.

mod support;

use flux_core_judge::{Cut, calls, found, stops};
use flux_core_parser::{Parser, Sink};
use support::{finds, stopped, told};

const BLOCK: usize = 64 * 1024;
const BLOCKS_HELD_TO_VTE: u64 = 256;
const MOST_OSC_BYTES: usize = 2 * 1024 * 1024;
const FAR_PAST_ANY_MOST: usize = 3_000_000;
const OVER_AND_OVER: usize = 20_000;

struct Seeded(u64);

impl Seeded {
    fn next(&mut self, under: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33_u32) % under
    }

    fn one_of(&mut self, bytes: &[u8]) -> u8 {
        let at = usize::try_from(self.next(u64::try_from(bytes.len()).unwrap_or(1))).unwrap_or(0);
        bytes.get(at).copied().unwrap_or(0)
    }

    fn any(&mut self) -> u8 {
        u8::try_from(self.next(256)).unwrap_or(0)
    }
}

// A block that leans on what sequences are made of, so that most of
// it is inside one: an ESC, what may follow it, numbers, marks, last
// bytes, the bytes that end a string, and starts of characters.
fn hostile(seed: u64, length: usize) -> Vec<u8> {
    let mut seeded = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut bytes = Vec::with_capacity(length);
    while bytes.len() < length {
        let byte = match seeded.next(20) {
            0..=1 => 0x1B,
            2..=3 => seeded.one_of(b"[[[]]PX^_"),
            4..=8 => seeded.one_of(b"0123456789;;;:"),
            9 => seeded.one_of(b"?><= !$#"),
            10..=11 => seeded.one_of(b"mmHJKABCDhlbcnpqrstuSMT@\\"),
            12 => seeded.one_of(b"\x07\x18\x1a\x9c\x0a\x0d\x7f"),
            13 => seeded.one_of(b"\xc2\xc3\xe2\xf0\x80\x85\x9f\xbf\xff"),
            14..=16 => seeded.one_of(b"abcxyz 4810"),
            _ => seeded.any(),
        };
        bytes.push(byte);
    }
    bytes
}

#[test]
fn bytes_meant_to_break_it_are_read_as_vte_reads_them() {
    let mut seeded = Seeded(7);
    for seed in 0..BLOCKS_HELD_TO_VTE {
        let bytes = hostile(seed, BLOCK);
        let small = usize::try_from(seeded.next(40)).unwrap_or(0) + 1;
        let wanted = calls(&bytes, Cut::Whole);
        let machine = found(&bytes, Cut::Whole);
        let reader = stops(&bytes);
        for cut in [Cut::Whole, Cut::Each(small), Cut::Each(4096)] {
            assert!(
                told(&bytes, cut) == wanted,
                "calls differ: seed {seed}, {cut:?}"
            );
            assert!(
                finds::found(&bytes, cut) == machine,
                "the machines differ: seed {seed}, {cut:?}"
            );
            assert!(
                stopped::stopped(&bytes, cut) == reader,
                "stops differ: seed {seed}, {cut:?}"
            );
        }
    }
}

// Pure noise, with no lean: every byte as likely as any other.
#[test]
fn noise_is_read_as_vte_reads_it() {
    let mut seeded = Seeded(99);
    for block in 0..BLOCKS_HELD_TO_VTE / 4 {
        let bytes: Vec<u8> = (0..BLOCK).map(|_| seeded.any()).collect();
        let wanted = calls(&bytes, Cut::Whole);
        for cut in [Cut::Whole, Cut::Each(1), Cut::Each(13)] {
            assert!(
                told(&bytes, cut) == wanted,
                "calls differ: block {block}, {cut:?}"
            );
        }
        assert!(
            stopped::stopped(&bytes, Cut::Each(5)) == stops(&bytes),
            "stops differ: block {block}"
        );
    }
}

fn repeated(before: &[u8], byte: &[u8], after: &[u8]) -> Vec<u8> {
    let mut bytes = before.to_vec();
    for _ in 0..OVER_AND_OVER {
        bytes.extend(byte);
    }
    bytes.extend(after);
    bytes
}

// Each thing kept, fed far past its most, then plain sequences to
// show the parser is whole after it.
#[test]
fn each_thing_kept_is_fed_past_its_most() {
    let after = b"m\x1b\\\x18ok\x1b[1;2H\x1b]2;t\x07";
    for (before, byte) in [
        (&b"\x1b["[..], &b"9"[..]),
        (b"\x1b[", b";"),
        (b"\x1b[", b"1;"),
        (b"\x1b[", b":"),
        (b"\x1b[", b" "),
        (b"\x1b[1", b"?"),
        (b"\x1b", b"("),
        (b"\x1b", b"\x1b"),
        (b"\x1bP", b"7;"),
        (b"\x1bP1$q", b"data"),
        (b"\x1b_", b"swallowed"),
        (b"\x1b]", b";"),
        (b"\x1b]0;", b"\x01"),
        (b"\xf0", b"\x80"),
        (b"", b"\xf0\x9f"),
        (b"", b"\x1b["),
        (b"", b"\x1b]"),
        (b"a", b"\x1b[9b"),
    ] {
        let bytes = repeated(before, byte, after);
        let wanted = calls(&bytes, Cut::Whole);
        let reader = stops(&bytes);
        for cut in [Cut::Whole, Cut::Each(1), Cut::Each(4096)] {
            assert!(
                told(&bytes, cut) == wanted,
                "{before:x?} then {byte:x?} over and over, {cut:?}"
            );
            assert!(
                stopped::stopped(&bytes, cut) == reader,
                "stops: {before:x?} then {byte:x?}"
            );
        }
    }
}

struct Nobody;

impl Sink for Nobody {}

// An OSC a program never ends. The parser keeps the most it says it
// keeps and no more, and is whole once the OSC does end.
#[test]
fn an_osc_never_ended_does_not_grow() {
    let mut parser = Parser::new();
    parser.all(b"\x1b]2;", &mut Nobody);
    let piece = [b'x'; 4096];
    for _ in 0..FAR_PAST_ANY_MOST / piece.len() {
        parser.all(&piece, &mut Nobody);
    }
    let Ok(step) = parser.next(b"\x07", &mut Nobody) else {
        panic!("a stop was left unapplied");
    };
    assert!(step.stopped, "an OSC's end is a stop");
    let kept: usize = parser.osc().parts().map(<[u8]>::len).sum();
    assert!(kept <= MOST_OSC_BYTES, "{kept} bytes of an OSC kept");
    assert!(parser.osc().is_too_long());
    parser.apply(&mut Nobody);
    assert_eq!(
        told(b"\x1b]2;t\x07", Cut::Whole),
        calls(b"\x1b]2;t\x07", Cut::Whole)
    );
}
