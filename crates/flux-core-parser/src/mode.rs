// A mode set or reset by `CSI … h` and `CSI … l`. One the parser has
// no name for is handed on by its number: what it means, if anything,
// is the screen's to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Insert,
    LineFeedNewLine,
    Unknown(u16),
}

// A mode of the private kind, `CSI ? … h` and `CSI ? … l`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PrivateMode {
    CursorKeys,
    ColumnMode,
    Origin,
    LineWrap,
    BlinkingCursor,
    ShowCursor,
    ReportMouseClicks,
    ReportCellMouseMotion,
    ReportAllMouseMotion,
    ReportFocusInOut,
    Utf8Mouse,
    SgrMouse,
    AlternateScroll,
    UrgencyHints,
    SwapScreenAndSetRestoreCursor,
    BracketedPaste,
    SyncUpdate,
    Unknown(u16),
}

impl Mode {
    pub(crate) const fn of(number: u16) -> Self {
        match number {
            4 => Self::Insert,
            20 => Self::LineFeedNewLine,
            _ => Self::Unknown(number),
        }
    }

    // The number a program writes for it: an answer about a mode
    // names it so.
    #[must_use]
    pub const fn number(self) -> u16 {
        match self {
            Self::Insert => 4,
            Self::LineFeedNewLine => 20,
            Self::Unknown(number) => number,
        }
    }
}

impl PrivateMode {
    pub(crate) const fn of(number: u16) -> Self {
        match number {
            1 => Self::CursorKeys,
            3 => Self::ColumnMode,
            6 => Self::Origin,
            7 => Self::LineWrap,
            12 => Self::BlinkingCursor,
            25 => Self::ShowCursor,
            1000 => Self::ReportMouseClicks,
            1002 => Self::ReportCellMouseMotion,
            1003 => Self::ReportAllMouseMotion,
            1004 => Self::ReportFocusInOut,
            1005 => Self::Utf8Mouse,
            1006 => Self::SgrMouse,
            1007 => Self::AlternateScroll,
            1042 => Self::UrgencyHints,
            1049 => Self::SwapScreenAndSetRestoreCursor,
            2004 => Self::BracketedPaste,
            2026 => Self::SyncUpdate,
            _ => Self::Unknown(number),
        }
    }

    #[must_use]
    pub const fn number(self) -> u16 {
        match self {
            Self::CursorKeys => 1,
            Self::ColumnMode => 3,
            Self::Origin => 6,
            Self::LineWrap => 7,
            Self::BlinkingCursor => 12,
            Self::ShowCursor => 25,
            Self::ReportMouseClicks => 1000,
            Self::ReportCellMouseMotion => 1002,
            Self::ReportAllMouseMotion => 1003,
            Self::ReportFocusInOut => 1004,
            Self::Utf8Mouse => 1005,
            Self::SgrMouse => 1006,
            Self::AlternateScroll => 1007,
            Self::UrgencyHints => 1042,
            Self::SwapScreenAndSetRestoreCursor => 1049,
            Self::BracketedPaste => 2004,
            Self::SyncUpdate => 2026,
            Self::Unknown(number) => number,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Mode, PrivateMode};

    #[test]
    fn a_mode_s_number_names_the_same_mode() {
        for number in 0..=u16::MAX {
            assert_eq!(Mode::of(number).number(), number);
            assert_eq!(PrivateMode::of(number).number(), number);
        }
    }
}
