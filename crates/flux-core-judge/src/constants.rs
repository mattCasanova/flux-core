// The generator's stock: text, controls and sequences, well formed
// and broken, that a seed picks from. Each list holds what has caught
// a parser out, here or in `vte`.

pub(crate) const ESCAPE: u8 = 0x1B;
pub(crate) const SEED_SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;
// How many kinds of piece `mix` picks among, and the most bytes of
// plain text or of noise one piece holds.
pub(crate) const KINDS: usize = 16;
pub(crate) const MOST_PLAIN: usize = 90;
pub(crate) const MOST_NOISE: usize = 6;
// A sequence may hold more numbers than `vte` keeps (32).
pub(crate) const NUMBERS_PAST_THE_MOST: usize = 28;
pub(crate) const MOST_NUMBERS: usize = 7;
pub(crate) const PRINTABLE: u8 = 0x5F;
pub(crate) const WORDS_A_LINE: u32 = 8;
pub(crate) const COLORS: u32 = 256;
pub(crate) const LONG_LINE: usize = 5000;

pub(crate) const WORDS: &[&str] = &[
    "ls",
    "café",
    " à la crème",
    "naïve ",
    "日本語",
    "🙂",
    "x",
    "The quick brown fox ",
    "a\u{7f}b",
    "\u{85}",
    "é",
    "\u{9c}",
    "~",
    "    ",
    "0123456789012345678901234567890123456789",
    "\u{FFFD}",
    "ß\n",
    "é\x1b[1m",
];
pub(crate) const CONTROLS: &[u8] = &[
    0x00, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x18, 0x1A, 0x1F, 0x7F, 0x0A, 0x0D,
];
pub(crate) const FINALS: &[u8] = b"@ABCDEFGHIJKLMPSTWXZ`abcdefghklmnpqrstuvxyz{|}~[]\\^_mmmmHHKJ";
pub(crate) const NUMBERS: &[&str] = &[
    "", "0", "1", "2", "3", "4", "5", "6", "7", "22", "23", "38", "48", "58", "255", "256", "300",
    "1049", "2026", "65535", "65536", "99999999", "14", "18", "25", "4", "20", "39", "97", "107",
];
pub(crate) const SEPARATORS: &[&str] = &[";", ";", ";", ";", ":", "::"];
pub(crate) const MARKS_BEFORE: &[&str] = &["", "", "", "", "?", ">", "<", "=", "??"];
pub(crate) const MARKS_AFTER: &[&str] = &["", "", "", "", "", " ", "$", "#", " $", "!\"#", "$1"];
pub(crate) const OSCS: &[&str] = &[
    "0;a title",
    "2;",
    "",
    "8;;http://a.example/x;y",
    "4;1;rgb:ff/00/00",
    "52;c;aGk=",
    "0;caf\u{e9}",
    "133;A",
    "1;2;3;4;5;6;7;8;9;10;11;12;13;14;15;16;17;18;19",
    ";",
    "0;a\tb\x01c",
    "7;file://host/a\u{9c}b",
];
pub(crate) const OSC_ENDS: &[&[u8]] = &[
    b"\x07",
    b"\x1b\\",
    b"\x18",
    b"\x1a",
    b"\x1b[1m",
    b"\x1b",
    b"\x9c\x07",
];
pub(crate) const ESCAPES: &[&str] = &[
    "D", "E", "H", "M", "Z", "c", "7", "8", "#8", "=", ">", "(B", ")0", "*B", "+0", "(0", "\\",
    "N", "n", "-0", "#9", "((B", " F", "(((B", "%G", "6",
];
pub(crate) const STRINGS: &[&[u8]] = &[
    b"\x1bPq#0;2;0;0;0\x1b\\",
    b"\x1bP1$r0m\x9cx",
    b"\x1bPq\xe2\x9c\x9cabc",
    b"\x1b_Gf=24;AAAA\x1b\\",
    b"\x1b^pm\x07still\x1b\\",
    b"\x1bXsos\x18",
    b"\x1bP?1;2\x1a",
    b"\x1bP1;2 q\x07\x0a\x9c",
    b"\x1bP1<2qabc\x9cdef\x1b\\",
    b"\x1bP 1qabc\x9cdef\x1b\\",
    b"\x1bP\x0a\x7f\x9cq\x1b[1m\x9c",
];
pub(crate) const BROKEN: &[&[u8]] = &[
    b"\x1b[",
    b"\x1b[1;",
    b"\x1b[38;2;1;2",
    b"\x1b]0;half",
    b"\x1b",
    b"\x1b\x1b[1m",
    b"\x1b[1\x0a;3m",
    b"\x1b[1\x18m",
    b"\x1b[1\x1a2m",
    b"\x1b[3\x1b[4m",
    b"\x1b[\x7f1\xc3m",
    b"\x9b1m",
    b"\x9d0;t\x07",
    b"\xc3",
    b"\xe2\x82",
    b"\xf0\x9f\x99",
    b"\xff",
    b"\xc0\xaf",
    b"\xed\xa0\x80",
    b"\x80",
    b"\x9f",
    b"\xc2",
    b"\xe2\x9c",
    b"\xf4\x90\x80\x80",
    b"\x1b[?1;2$p",
    b"\x1b[1 2m",
    b"\x1b[1?2m",
    b"\x1b \x0a\x7fF",
    b"\x1b\x80\x7f[1m",
    b"\xc3\x1b[1m",
    b"\xc3\x0a",
    b"\xe2\x82\x0d\xac",
];
// Flux's reader's own numbers, for the stand-in of it.
pub(crate) const OSC_MOST: usize = 2 * 1024 * 1024;
pub(crate) const OSC_PARTS_KEPT: usize = 16;
pub(crate) const ZSH_DRAWS_AFTER: [u16; 3] = [0, 27, 24];
pub(crate) const LENGTH_BYTES: usize = 4;
