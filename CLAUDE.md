# flux-core

The terminal core for Flux (`github.com/mattCasanova/flux`): a parser
for what a program writes to a terminal, and a screen buffer (the
screen's cells held in memory) with the lines
that have left it. It is built beside the library Flux uses today
(`alacritty_terminal`, over `vte`) and takes its place a stage at a
time. The goal is speed, with the screen known to be right.

## Where things are

- `crates/flux-core-parser`: the parser, the first stage built.
- `crates/flux-core-judge`: the parser Flux uses today, written down:
  every call `vte` makes for the same bytes, a seeded maker of
  bytes, and the ways a stream is cut into reads. Tests and benches
  alone name it. `scripts/bench-parser.sh` times `vte` through it,
  and the core's parser beside it as that is built.
- `crates/flux-core-screenbuffer`: the screen buffer, the second
  stage, being built: the cells of the screen a program writes to
  and the rows that have left it. It draws nothing.
- `crates/flux-core-screenbuffer-judge`: the library's screen buffer
  (`alacritty_terminal`), fed by the core's parser, and what either
  one is seen to hold, as plain values to compare. Tests and benches
  alone name it. `scripts/bench-screenbuffer.sh` times the two.
- `crates/flux-core-floor`: throwaway benches that say how fast the
  core's shape can go. Deleted when the core exists.
  `scripts/bench-floor.sh` runs them.
- The plan: `~/workspace/flux/plans/core/`. `README.md` there has the
  checklist; `stages.md` says what is built in what order.
- Flux's checkout is expected beside this one, at `../flux`.

## The core's own rules

- **It knows nothing of Flux.** No Flux crate is named here. The core
  keeps lines; it knows nothing of blocks, panes or shells' prompts
  beyond the sequences a shell writes.
- **It reads no clock.** Whatever turns on the time is handed a
  moment by its caller.
- **Nothing is copied** from Alacritty, `vte`, Ghostty or Warp. They
  are read for ideas. Warp's terminal crate is AGPL: none of it is
  quoted anywhere, comments and commit messages included.
- **Each new part is checked against the old part that does its
  job**, fed the same bytes: the parser against `vte`, the screen buffer
  against the library's. `vte` and `alacritty_terminal` are named by
  tests alone and are held at the versions Flux builds.
- **A claim of speed is a number**: instructions counted on the
  floods, before and after, by the bench script.

## Unsafe

Matt, 2026-12-30: the core may use `unsafe` where it buys speed, with
care. Flux itself still may not. The terms (Claude's wording):

- The workspace denies `unsafe`. One small named module may allow
  it, by `#[expect(unsafe_code, reason = "…")]`; it is not spread
  through the code.
- Each use has a bench number beside it that says what it buys, and
  a safe twin that does the same job. Tests feed both the same bytes
  and they must agree.
- Each block says why it is sound (`// SAFETY:`), and does one
  unsafe thing.
- Code with `unsafe` in it runs under Miri in CI.
- Safe first: a use is added when a bench shows the safe way falls
  short, and not before.

## Code rules

Flux's, as they are in its `CLAUDE.md`:

- Fixed values live in the crate's `constants.rs`, never inline.
- Errors are values. No `unwrap`/`expect`/`panic!` in shipped code.
- No comment says what the code does. A comment says why, only when
  the code cannot. No doc comments on items, no file headers.
- No bare `as` casts: a conversion is named.
- A test of what a crate makes public goes in its `tests/` folder.
  A test of a private function stays at the foot of its file, and
  those are few and small.
- An exception to a lint is `#[expect(lint, reason = "…")]`, never
  `#[allow]`.
- A new third-party crate waits for Matt's yes. Yes so far: `memchr`;
  `vte`, `alacritty_terminal` and `unicode-width` for tests alone.
- A source file past 400 lines of code warns, and past 500 fails.
  Tests are not counted.
- No globals, singletons or mutable statics.

## Checks

```
scripts/check.sh            # everything: what CI runs
scripts/check.sh --commit   # gitleaks, format, clippy, --lib --bins
scripts/check.sh --push     # the same fast gate as a commit
scripts/drift.sh            # where a copy of Flux's checks differs
scripts/bench-floor.sh      # the floor benches, on Flux's three floods
scripts/bench-parser.sh     # the parser against `vte`, at six sizes of read
scripts/bench-screenbuffer.sh  # parser and screen buffer, the core's against the library's
```

- The hooks live in `.githooks`, turned on with
  `git config core.hooksPath .githooks`.
- The checks are copies of Flux's, and Flux is the source: a change
  to a shared check is made in Flux first and copied here in the
  same sitting. `scripts/drift.sh` fails where the compiler's version
  or the lints differ from Flux's, and warns for the other copies.
- Every warning is an error in the checks.
- `cargo deny` reads the network: run `scripts/check.sh` outside
  Claude Code's sandbox.
- Flux takes the core from git by tag. A tag is cut only from a
  commit whose checks passed.
- A push to `master` needs Matt's word (Matt, 2026-12-30). Commit
  each finished step locally, with the checks passing, and ask.
- How work goes across this repo and Flux: `~/workspace/flux/SOP.md`.
