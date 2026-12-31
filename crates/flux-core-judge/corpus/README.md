# Bytes found by others

`ghostty-fuzz.bin` holds 3,623 inputs from Ghostty's fuzz corpus
(`test/fuzz-libghostty/corpus` at commit `96e0008d`): the bytes its
fuzzer found that reach a new part of its parser. They are data and
no code. Ghostty is MIT licensed; its license is beside this file.

Each input is a length (four bytes, low byte first) and then that
many bytes. Inputs over 4 KiB are left out, and each kept once. The
inputs of Ghostty's OSC target are an OSC's own bytes, so each has
`ESC ]` put before it and an end after it.

The tests feed each to the core's parser and to `vte`, and the two
must agree.
