#!/usr/bin/env bash
# The core's checks are copies of Flux's, and Flux is the source. This
# says where a copy has come to differ. It reads Flux from the
# checkout beside this one, or from GitHub where there is none (CI).
# It warns and does not fail: `check.sh`, `deny.toml` and the CI file
# are written for the core and are not compared.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

flux_here="${FLUX_CHECKOUT:-$PWD/../flux}"
flux_there="https://raw.githubusercontent.com/mattCasanova/flux/master"

theirs() {
    if [ -f "$flux_here/$1" ]; then
        cat "$flux_here/$1"
    else
        curl -sSfL --max-time 20 "$flux_there/$1"
    fi
}

# A lint table with its comments and blank lines left out: the two
# repos word their reasons differently and must set the same lints.
lint_tables() {
    awk '/^\[workspace\.lints\./ { on = 1 } on' | grep -v '^[[:space:]]*#' | grep -v '^[[:space:]]*$'
}

channel() {
    grep '^channel' | head -1
}

differs=0
warn() {
    echo "drift: warning: $1 differs from Flux's" >&2
    differs=1
}

for file in clippy.toml .gitleaks.toml .githooks/pre-commit .githooks/pre-push; do
    if ! flux_copy=$(theirs "$file"); then
        echo "drift: warning: Flux's $file could not be read" >&2
        continue
    fi
    if [ "$flux_copy" != "$(cat "$file")" ]; then
        warn "$file"
    fi
done

if flux_manifest=$(theirs Cargo.toml); then
    if [ "$(printf '%s\n' "$flux_manifest" | lint_tables)" != "$(lint_tables <Cargo.toml)" ]; then
        warn "the lint tables in Cargo.toml"
    fi
else
    echo "drift: warning: Flux's Cargo.toml could not be read" >&2
fi

if flux_toolchain=$(theirs rust-toolchain.toml); then
    if [ "$(printf '%s\n' "$flux_toolchain" | channel)" != "$(channel <rust-toolchain.toml)" ]; then
        warn "the compiler's version in rust-toolchain.toml"
    fi
else
    echo "drift: warning: Flux's rust-toolchain.toml could not be read" >&2
fi

if [ "$differs" = 0 ]; then
    echo "drift: the copies match Flux's"
fi
