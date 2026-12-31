// How a stream is cut into reads. A terminal is handed whatever a
// read of the PTY gave, so a sequence or a character can be cut at
// any byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Whole,
    // Reads of this many bytes; none is taken as one.
    Each(usize),
    // Two reads, the first of this many bytes; past the end is whole.
    At(usize),
}

#[must_use]
pub fn pieces(bytes: &[u8], cut: Cut) -> Vec<&[u8]> {
    match cut {
        Cut::Whole => vec![bytes],
        Cut::Each(size) => bytes.chunks(size.max(1)).collect(),
        Cut::At(place) => {
            let (before, after) = bytes.split_at(place.min(bytes.len()));
            vec![before, after]
        }
    }
}
