#![cfg(test)]

// The core's table of widths against the crate the library asks:
// every character there is. The table is made from that crate, by
// the second test here, and this one holds it there.

use flux_core_screenbuffer::{Width, width};
use unicode_width::UnicodeWidthChar as _;

fn theirs(character: char) -> Width {
    match character.width() {
        None => Width::None,
        Some(0) => Width::Nought,
        Some(1) => Width::One,
        Some(_) => Width::Two,
    }
}

#[test]
fn every_character_is_as_wide_as_the_library_has_it() {
    for character in '\0'..=char::MAX {
        assert_eq!(
            width(character),
            theirs(character),
            "U+{:04X}",
            u32::from(character)
        );
    }
}

// Run by hand to make the table again when the crate's version
// moves: `cargo test -p flux-core-screenbuffer --test widths -- --ignored
// --nocapture`, and its output is `src/width_table.rs`.
#[test]
#[ignore = "makes the table; run by hand"]
fn the_table_made_from_the_library_s_crate() {
    for (name, wanted) in [("NOUGHT", Width::Nought), ("TWO", Width::Two)] {
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        for character in '\0'..=char::MAX {
            if theirs(character) != wanted {
                continue;
            }
            let number = u32::from(character);
            match ranges.last_mut() {
                // Surrogates lie between two characters and are no
                // character: a range may run across them.
                Some(last) if last.1 + 1 == number || (last.1 == 0xD7FF && number == 0xE000) => {
                    last.1 = number;
                }
                _ => ranges.push((number, number)),
            }
        }
        println!("pub(crate) const {name}: [u32; {}] = [", ranges.len() * 2);
        for (first, last) in ranges {
            println!("    {first:#06X}, {last:#06X},");
        }
        println!("];\n");
    }
}
