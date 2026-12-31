#!/usr/bin/env bash
# The parser's bench: what each parser costs on a file, with no screen
# behind it, at each size of read. `vte` with its layer, as Flux runs
# it today, is the line to beat. For each file, way and size: the
# instructions and cycles of the parse alone (the run's, less those
# of a run that reads the file and parses nothing) and its
# milliseconds, each the least of five runs. Instructions hold from
# run to run; cycles want a quiet machine. Every way must count the
# same characters and calls for a file, or the bench stops: a parser
# that drops bytes cannot win.
#
#   scripts/bench-parser.sh [bytes_a_read...]
#
#   FLOODS="colored long-lines"   only these files
#   WAYS="vte"                    only these ways (vte, today, core,
#                                 vte-machine, machine)
#
# Run it outside Claude Code's sandbox: `/usr/bin/time -l` counts
# nothing inside it.
set -euo pipefail

cd "$(dirname "$0")/.."
. scripts/floods.sh

cargo build --release --locked -p flux-core-parser --example bench
bench=target/release/examples/bench

if [ $# -eq 0 ]; then set -- 1 4 16 64 1024 65536; fi
ways=${WAYS:-vte today core}

# The least instructions, cycles and milliseconds of five runs, and
# the characters and calls counted.
least() {
    for _ in 1 2 3 4 5; do
        /usr/bin/time -l "$bench" "$floods/$1" "$2" "$3" >"$work/said" 2>"$work/used"
        awk -v ms="$(awk '{ print $(NF - 1) }' "$work/said")" \
            -v counted="$(awk '{ print $8 "/" $10 }' "$work/said")" '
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
                echo "bench-parser: $way counted $counted on $flood at reads of $bytes, and the first way $answer" >&2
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
