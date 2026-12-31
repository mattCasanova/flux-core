use crate::constants::{
    ALTERNATE_SCROLL, APP_CURSOR, APP_KEYPAD, BRACKETED_PASTE, FOCUS_IN_OUT, INSERT,
    LINE_FEED_NEW_LINE, MOUSE_CLICKS, MOUSE_DRAG, MOUSE_MOTION, ORIGIN, OTHER_SCREEN, SGR_MOUSE,
    SHOW_CURSOR, URGENCY_HINTS, UTF8_MOUSE, WRAP,
};

// What a program has switched on, each on or off. The screen acts on
// four of them (`WRAP`, `ORIGIN`, `INSERT`, `OTHER_SCREEN`); the rest
// it keeps for whoever draws it and sends it keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Modes(u32);

impl Modes {
    pub const NONE: Self = Self(0);
    pub const SHOW_CURSOR: Self = Self(1 << SHOW_CURSOR);
    pub const APP_CURSOR: Self = Self(1 << APP_CURSOR);
    pub const APP_KEYPAD: Self = Self(1 << APP_KEYPAD);
    pub const MOUSE_CLICKS: Self = Self(1 << MOUSE_CLICKS);
    pub const BRACKETED_PASTE: Self = Self(1 << BRACKETED_PASTE);
    pub const SGR_MOUSE: Self = Self(1 << SGR_MOUSE);
    pub const MOUSE_MOTION: Self = Self(1 << MOUSE_MOTION);
    // A line that reaches the last column goes on in the next row.
    pub const WRAP: Self = Self(1 << WRAP);
    pub const LINE_FEED_NEW_LINE: Self = Self(1 << LINE_FEED_NEW_LINE);
    // Rows are counted from the region's top, and the cursor is held
    // inside it.
    pub const ORIGIN: Self = Self(1 << ORIGIN);
    // A character written pushes those after it along the row.
    pub const INSERT: Self = Self(1 << INSERT);
    pub const FOCUS_IN_OUT: Self = Self(1 << FOCUS_IN_OUT);
    // The other screen is in front: no row of it goes to wait.
    pub const OTHER_SCREEN: Self = Self(1 << OTHER_SCREEN);
    pub const MOUSE_DRAG: Self = Self(1 << MOUSE_DRAG);
    pub const UTF8_MOUSE: Self = Self(1 << UTF8_MOUSE);
    pub const ALTERNATE_SCROLL: Self = Self(1 << ALTERNATE_SCROLL);
    pub const URGENCY_HINTS: Self = Self(1 << URGENCY_HINTS);

    // The three ways a mouse is told of: a program has one at a time.
    pub const ANY_MOUSE: Self = Self::MOUSE_CLICKS
        .with(Self::MOUSE_DRAG)
        .with(Self::MOUSE_MOTION);

    // As a screen starts.
    pub const AT_FIRST: Self = Self::SHOW_CURSOR
        .with(Self::WRAP)
        .with(Self::ALTERNATE_SCROLL)
        .with(Self::URGENCY_HINTS);

    #[must_use]
    pub const fn with(self, modes: Self) -> Self {
        Self(self.0 | modes.0)
    }

    #[must_use]
    pub const fn without(self, modes: Self) -> Self {
        Self(self.0 & !modes.0)
    }

    #[must_use]
    pub const fn has(self, modes: Self) -> bool {
        self.0 & modes.0 == modes.0
    }

    #[must_use]
    pub const fn turned(self, modes: Self, on: bool) -> Self {
        if on {
            self.with(modes)
        } else {
            self.without(modes)
        }
    }
}
