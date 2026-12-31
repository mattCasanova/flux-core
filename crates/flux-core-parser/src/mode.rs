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
