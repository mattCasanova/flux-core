# flux-core

The terminal core for [Flux](https://github.com/mattCasanova/flux), a
GPU terminal with command blocks: a parser for what a program writes
to a terminal, and a screen buffer with the lines that have left it.

It is being written. Nothing here is ready to use.

## Why

Flux reads a program's output with a library made for another
terminal, and then turns what the library keeps into its own lines.
A core made for Flux reads each byte once and keeps lines in the
shape Flux wants. The goal is speed.

## Checks

```
git config core.hooksPath .githooks
scripts/check.sh
```

## License

MIT.
