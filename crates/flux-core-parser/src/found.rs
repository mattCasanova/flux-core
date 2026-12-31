// How an OSC ended. One cut short by a cancel or by another sequence
// counts as ended by ST: only a bell is told apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OscEnd {
    Bell,
    St,
}

// Why an OSC may not be read as the program wrote it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotWhole {
    TooLong,
    // As many parts as are kept: what followed them may be lost.
    TooManyParts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cleared {
    Screen,
    Scrollback,
}

// Mode 2026: a program asks that what it writes be shown in one go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Batch {
    Began,
    Ended,
}

// How much a sequence may move off the screen's top by itself, as it
// is written: the one kind of thing that moves more than it has
// bytes. What that comes to on a screen is the caller's to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pushes {
    Rows(u16),
    Screen,
    // The last character again, this many times.
    Characters(u16),
}

// How the cursor came to where zsh is about to draw its prompt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Draw {
    // Rows it went up since anything was last written.
    pub up: usize,
    // What was last written was a line feed.
    pub under_a_line: bool,
}

// What `next` stopped for: something in the sequence just read that
// the caller must act on before or after it is applied. The parser
// tells nobody; it hands these back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Found {
    // Read it with `Parser::osc`.
    Osc(OscEnd),
    OscNotWhole(NotWhole),
    Cleared(Cleared),
    Reset,
    // A mode that may switch screens was set or reset. Whether they
    // switched is the screen's to say.
    ScreenAsked,
    Batch(Batch),
    // The screen may answer this one.
    MayAnswer,
    MayPush(Pushes),
    // An erase of all from the cursor down, and the draw it begins
    // where zsh's three looks came straight before it.
    ErasedBelow(Option<Draw>),
    // The cursor went up.
    Up,
    // `CSI > q`: the terminal's name and version were asked.
    AskedItsName,
}
