#!/usr/bin/env bash
# The floor benches: what the least a core could do costs on a flood,
# with no window and no PTY. The floods are Flux's three
# (`flux/scripts/perf-floods.sh`), so the numbers sit beside those of
# `flux/scripts/perf-core.sh`. For each, the instructions and cycles
# of the scan alone (the run's, less those of a run that reads the
# file and scans nothing) and its milliseconds, each the least of
# five runs. Instructions hold from run to run; the others do not.
#
#   scripts/bench-floor.sh [bytes_a_read...]
set -euo pipefail

cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cargo build --release --locked -p flux-core-floor --example scan

# Not `seq`: a Mac's prints `1e+06` for each number past 999,999, so
# half the flood would be one short line a million times over.
perl -e 'print "$_\n" for 1 .. 2000000' >"$work/short-lines"
perl -e 'for my $n (1 .. 200000) { print map({ sprintf "\e[%d;38;5;%dmword%d ", $_ % 2, ($n * 7 + $_ * 31) % 256, $_ } 1 .. 8), "\e[0m\n" }' >"$work/colored"
perl -e 'for my $n (1 .. 5000) { print substr("$n the quick brown fox " x 250, 0, 5000), "\n" }' >"$work/long-lines"

if [ $# -eq 0 ]; then set -- 1024 65536; fi
# The least instructions, cycles and milliseconds of five runs.
least() {
    for _ in 1 2 3 4 5; do
        /usr/bin/time -l target/release/examples/scan "$work/$1" "$2" "$3" \
            >"$work/said" 2>"$work/used"
        awk -v ms="$(awk '{ print $(NF - 1) }' "$work/said")" '
            /instructions retired/ { instructions = $1 }
            /cycles elapsed/ { cycles = $1 }
            END { printf "%.1f %.1f %.2f\n", instructions / 1e6, cycles / 1e6, ms }
        ' "$work/used"
    done | awk '
        NR == 1 || $1 < instructions { instructions = $1 }
        NR == 1 || $2 < cycles { cycles = $2 }
        NR == 1 || $3 < ms { ms = $3 }
        END { print instructions, cycles, ms }
    '
}

printf '%-12s %-13s %9s %15s %9s %7s\n' flood way read_bytes instructions_m cycles_m ms
for flood in short-lines colored long-lines; do
    for bytes in "$@"; do
        read -r no_instructions no_cycles _ < <(least "$flood" nothing "$bytes")
        for way in byte-by-byte together two-passes vte vte-ansi; do
            read -r instructions cycles ms < <(least "$flood" "$way" "$bytes")
            awk -v flood="$flood" -v way="$way" -v bytes="$bytes" -v ms="$ms" \
                -v instructions="$instructions" -v cycles="$cycles" \
                -v no_instructions="$no_instructions" -v no_cycles="$no_cycles" '
                BEGIN {
                    printf "%-12s %-13s %9s %15.0f %9.0f %7s\n", flood, way, bytes,
                        instructions - no_instructions, cycles - no_cycles, ms
                }'
        done
    done
done
