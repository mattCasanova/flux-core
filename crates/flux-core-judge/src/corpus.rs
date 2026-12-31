use crate::constants::LENGTH_BYTES;

static GHOSTTY_FUZZ: &[u8] = include_bytes!("../corpus/ghostty-fuzz.bin");

// The inputs Ghostty's fuzzer found (`corpus/README.md`), each as the
// bytes a program might write.
#[must_use]
pub fn ghostty_fuzz() -> Vec<&'static [u8]> {
    let mut inputs = Vec::new();
    let mut rest = GHOSTTY_FUZZ;
    while let Some((length, after)) = rest.split_first_chunk::<LENGTH_BYTES>() {
        let length = usize::try_from(u32::from_le_bytes(*length)).unwrap_or(usize::MAX);
        let Some((input, after)) = after.split_at_checked(length) else {
            break;
        };
        inputs.push(input);
        rest = after;
    }
    inputs
}
