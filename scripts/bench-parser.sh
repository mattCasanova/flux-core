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
floods=target/parser-floods
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
vtebench=${VTEBENCH:-$HOME/src/vtebench/benchmarks}
columns=118
lines=41
mkdir -p "$floods"

cargo build --release --locked -p flux-core-parser --example bench
bench=target/release/examples/bench

make() {
    local name=$1
    shift
    if [ ! -s "$floods/$name" ]; then
        "$@" >"$floods/$name.part"
        mv "$floods/$name.part" "$floods/$name"
    fi
}

# vtebench's scripts ask the terminal its size, and there is none
# here: the lines that ask are given the size instead, and the rest
# of each script runs as it is written.
sized() {
    sed -e "s|^columns=.*|columns=$columns|" -e "s|^lines=.*|lines=$lines|" \
        -e 's|^tty=.*||' "$vtebench/$1/benchmark" | sh
}

# Each of vtebench's is one pass of its script; a pass is small, so
# it is written out many times over, as vtebench itself does.
again() {
    local times=$1 pass="$work/pass"
    shift
    "$@" >"$pass"
    for _ in $(seq "$times"); do cat "$pass"; done
}

# Flux's three floods (`flux/scripts/perf-floods.sh`). Not `seq`: a
# Mac's prints `1e+06` for each number past 999,999.
make short-lines perl -e 'print "$_\n" for 1 .. 2000000'
make colored perl -e 'for my $n (1 .. 200000) { print map({ sprintf "\e[%d;38;5;%dmword%d ", $_ % 2, ($n * 7 + $_ * 31) % 256, $_ } 1 .. 8), "\e[0m\n" }'
make long-lines perl -e 'for my $n (1 .. 5000) { print substr("$n the quick brown fox " x 250, 0, 5000), "\n" }'
make truecolor perl -e 'for my $n (1 .. 200000) { print map({ sprintf "\e[38;2;%d;%d;%dmword%d ", ($n * 7 + $_ * 31) % 256, ($n * 3) % 256, $_ * 30, $_ } 1 .. 8), "\e[0m\n" }'
# Made, not recorded: an editor writes a few of these, never so many.
make private-modes perl -e 'print "\e[?25lhello\e[?25h\e[?2004h, world\e[?1049l\e[?1;1000h\r\n" x 400000'
if [ -d "$vtebench" ]; then
    make cursor_motion again 20 sized cursor_motion
    make dense_cells again 4 sized dense_cells
    make medium_cells again 100 cat "$vtebench/medium_cells/vim_session"
    make unicode again 40 cat "$vtebench/unicode/symbols"
else
    echo "bench-parser: no vtebench at $vtebench; its files are left out" >&2
fi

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
