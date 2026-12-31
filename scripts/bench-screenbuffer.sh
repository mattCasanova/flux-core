#!/usr/bin/env bash
# The screen's bench: what the parser and a screen behind it cost on
# a file, at each size of read. The library's screen, fed by the
# core's parser as Flux feeds it today, is the line to beat; the
# core's own screen is timed beside it as it is built. For each file,
# way and size: the instructions and cycles of the work alone (the
# run's, less those of a run that reads the file and does nothing)
# and its milliseconds, each the least of five runs. Every way must
# end with the same screen for a file, or the bench stops: a screen
# that drops what it is told cannot win.
#
#   scripts/bench-screenbuffer.sh [bytes_a_read...]
#
#   FLOODS="colored long-lines"   only these files
#   WAYS="library"                only these ways (library)
#
# Run it outside Claude Code's sandbox: `/usr/bin/time -l` counts
# nothing inside it.
set -euo pipefail

cd "$(dirname "$0")/.."
. scripts/floods.sh

cargo build --release --locked -p flux-core-screenbuffer-judge --example screenbuffer_bench
bench=target/release/examples/screenbuffer_bench

if [ $# -eq 0 ]; then set -- 1024 65536; fi
ways=${WAYS:-library core}

# The least instructions, cycles and milliseconds of five runs, and
# the sum of the screen each run ended with.
least() {
    for _ in 1 2 3 4 5; do
        /usr/bin/time -l "$bench" "$floods/$1" "$2" "$3" >"$work/said" 2>"$work/used"
        awk -v ms="$(awk '{ print $(NF - 1) }' "$work/said")" \
            -v counted="$(awk '{ print $8 }' "$work/said")" '
            /instructions retired/ { instructions = $1 }
            /cycles elapsed/ { cycles = $1 }
            END { printf "%.1f %.1f %.2f %s\n", instructions / 1e6, cycles / 1e6, ms, counted }
        ' "$work/used"
    done | awk '
        NR == 1 || $1 < instructions { instructions = $1 }
        NR == 1 || $2 < cycles { cycles = $2 }
        NR == 1 || $3 < ms { ms = $3 }
        END { print instructions, cycles, ms, $4 }
    '
}

printf '%-14s %-8s %10s %15s %9s %8s\n' file way read_bytes instructions_m cycles_m ms
for flood in ${FLOODS:-$(ls "$floods")}; do
    for bytes in "$@"; do
        read -r no_instructions no_cycles _ _ < <(least "$flood" nothing "$bytes")
        answer=""
        for way in $ways; do
            read -r instructions cycles ms counted < <(least "$flood" "$way" "$bytes")
            if [ -z "$answer" ]; then answer=$counted; fi
            if [ "$counted" != "$answer" ]; then
                echo "bench-screenbuffer: $way ended with screen $counted on $flood at reads of $bytes, and the first way $answer" >&2
                exit 1
            fi
            awk -v flood="$flood" -v way="$way" -v bytes="$bytes" -v ms="$ms" \
                -v instructions="$instructions" -v cycles="$cycles" \
                -v no_instructions="$no_instructions" -v no_cycles="$no_cycles" '
                BEGIN {
                    printf "%-14s %-8s %10s %15.0f %9.0f %8s\n", flood, way, bytes,
                        instructions - no_instructions, cycles - no_cycles, ms
                }'
        done
    done
done
