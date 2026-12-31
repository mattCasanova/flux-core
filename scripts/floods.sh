# The files the benches read, made once and kept: Flux's three floods,
# two more of colors and modes, and vtebench's. Read by the bench
# scripts (`. scripts/floods.sh`), from the repo's root.
floods=target/parser-floods
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
vtebench=${VTEBENCH:-$HOME/src/vtebench/benchmarks}
columns=118
lines=41
mkdir -p "$floods"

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
