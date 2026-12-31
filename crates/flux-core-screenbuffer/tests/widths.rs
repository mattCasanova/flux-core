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

fn in_a_row(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

const fn packed(width: Width) -> u8 {
    match width {
        Width::One => 0,
        Width::Nought => 1,
        Width::Two => 2,
        Width::None => 3,
    }
}

// Run by hand to make the table again when the crate's version
// moves: `cargo test -p flux-core-screenbuffer --test widths -- --ignored
// --nocapture`, and its output is `src/width_table.rs`.
//
// The characters are cut into pages of 256. A page is 64 bytes, two
// bits a character; pages that are the same are kept once, and a
// first table says which page each is.
#[test]
#[ignore = "makes the table; run by hand"]
fn the_table_made_from_the_library_s_crate() {
    let mut kinds: Vec<[u8; 64]> = Vec::new();
    let mut which = Vec::new();
    for page in 0..0x1100_u32 {
        let mut bytes = [0_u8; 64];
        for within in 0..256_u32 {
            // A surrogate is no character, and is never asked after.
            let width = char::from_u32((page << 8) | within).map_or(Width::One, theirs);
            let at = usize::try_from(within / 4).expect("small");
            bytes[at] |= packed(width) << ((within % 4) * 2);
        }
        let kind = kinds
            .iter()
            .position(|kept| *kept == bytes)
            .unwrap_or_else(|| {
                kinds.push(bytes);
                kinds.len() - 1
            });
        which.push(u8::try_from(kind).expect("fewer than 256 kinds of page"));
    }
    println!("// Made by the test `the_table_made_from_the_library_s_crate`, from");
    println!("// `unicode-width` 0.2.3. Which kind of page each page of 256");
    println!("// characters is, and each kind: two bits a character.");
    println!("#[rustfmt::skip]");
    println!("pub(crate) const PAGES: [u8; {}] = [", which.len());
    for row in which.chunks(64) {
        println!("    {},", in_a_row(row));
    }
    println!("];\n");
    println!("#[rustfmt::skip]");
    println!(
        "pub(crate) const PAGE_KINDS: [[u8; 64]; {}] = [",
        kinds.len()
    );
    for kind in kinds {
        println!("    [{}],", in_a_row(&kind));
    }
    println!("];");
}
