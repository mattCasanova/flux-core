// Step 0 of the parser's plan: the judge held to itself. `vte` fed a
// stream whole is what the core's parser will be held to. These show
// that the kit can see a difference, and where `vte` itself gives
// other calls for the same bytes cut another way.
//
// Clippy counts only what is under `#[cfg(test)]` as test code:
// without it, it refuses these tests and the panics they use.
#![cfg(test)]

use flux_core_judge::{
    Call, Cut, calls, colored, counted, long_lines, mix, short_lines, within_ascii,
};

const SEEDS: u64 = 400;
const PIECES: usize = 40;
const SMALL_READS: [usize; 5] = [1, 2, 3, 5, 7];

fn characters(calls: &[Call]) -> String {
    calls
        .iter()
        .filter_map(|call| match call {
            Call::Character(character) => Some(*character),
            Call::Named { .. } => None,
        })
        .collect()
}

fn every_cut(bytes: &[u8]) -> Vec<Cut> {
    let mut cuts: Vec<Cut> = (1..bytes.len()).map(Cut::At).collect();
    cuts.extend(SMALL_READS.map(Cut::Each));
    cuts
}

#[test]
fn the_same_bytes_fed_whole_give_the_same_calls_twice() {
    for seed in 0..SEEDS {
        let bytes = mix(seed, PIECES);
        assert_eq!(
            calls(&bytes, Cut::Whole),
            calls(&bytes, Cut::Whole),
            "seed {seed}"
        );
    }
}

#[test]
fn a_stream_within_ascii_gives_the_same_calls_at_every_cut() {
    for seed in 0..SEEDS {
        let bytes = within_ascii(&mix(seed, PIECES));
        let whole = calls(&bytes, Cut::Whole);
        for cut in every_cut(&bytes) {
            assert_eq!(calls(&bytes, cut), whole, "seed {seed}, {cut:?}");
        }
    }
}

#[test]
fn the_floods_give_the_same_calls_at_every_size_of_read() {
    for (name, flood) in [
        ("short lines", short_lines(300)),
        ("colored", colored(40)),
        ("long lines", long_lines(3)),
    ] {
        let whole = calls(&flood, Cut::Whole);
        for size in [1, 4, 16, 64, 1024, 65536] {
            assert_eq!(
                calls(&flood, Cut::Each(size)),
                whole,
                "{name}, reads of {size}"
            );
        }
    }
}

// Fault B of `parser-spec.md`, section 9: the space after the é is
// lost. The core's parser must not do this, so it is held to `vte`
// fed whole.
#[test]
fn vte_loses_the_byte_after_a_two_byte_character_cut_by_a_read() {
    let said = "café à la crème".as_bytes();
    let inside_the_e = 4;
    assert_eq!(characters(&calls(said, Cut::Whole)), "café à la crème");
    assert_eq!(
        characters(&calls(said, Cut::At(inside_the_e))),
        "caféà la crème"
    );
}

// Fault A: a C1 control cut between its two bytes is printed.
#[test]
fn vte_prints_a_c1_control_cut_between_its_two_bytes() {
    let next_line = [0xC2, 0x85];
    assert_eq!(characters(&calls(&next_line, Cut::Whole)), "");
    assert_eq!(characters(&calls(&next_line, Cut::At(1))), "\u{85}");
}

#[test]
fn a_stream_with_bytes_past_ascii_is_where_vte_differs_by_the_cut() {
    let differing = (0..SEEDS)
        .filter(|seed| {
            let bytes = mix(*seed, PIECES);
            let whole = calls(&bytes, Cut::Whole);
            every_cut(&bytes)
                .into_iter()
                .any(|cut| calls(&bytes, cut) != whole)
        })
        .count();
    assert!(
        differing > 0,
        "the kit saw no difference in {SEEDS} streams"
    );
}

#[test]
fn the_count_a_bench_checks_by_agrees_with_the_calls_written_down() {
    for seed in 0..SEEDS {
        let bytes = mix(seed, PIECES);
        let written = calls(&bytes, Cut::Whole);
        let count = counted(&bytes, Cut::Whole);
        let told = written
            .iter()
            .filter(|call| matches!(call, Call::Character(_)))
            .count();
        assert_eq!(u64::try_from(told), Ok(count.characters), "seed {seed}");
        assert_eq!(
            u64::try_from(written.len() - told),
            Ok(count.calls),
            "seed {seed}"
        );
    }
}

#[test]
fn a_seed_gives_the_same_stream_each_time_and_another_seed_another() {
    assert_eq!(mix(7, PIECES), mix(7, PIECES));
    assert_ne!(mix(7, PIECES), mix(8, PIECES));
}
