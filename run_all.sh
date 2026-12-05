#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")"

cargo build --release --bins || exit 1

bins=$(awk '/^\[\[bin\]\]/{b=1;next} b&&/^name/{gsub(/"/,"",$3);print $3;b=0}' Cargo.toml | sort -V)

for bin in $bins; do
  echo "=== $bin ==="
  ./target/release/"$bin" || echo "!! $bin exited with status $?"
done
