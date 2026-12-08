#!/usr/bin/env bash
# Start a new Advent of Code year: create y<year>/ with its Cargo.toml and
# add it to the workspace. Days are then added with ./gen_day.sh.
#
# Usage: ./new_year.sh <year>
set -euo pipefail

GREEN="\033[0;32m"
RED="\033[0;31m"
BOLD="\033[1m"
RESET="\033[0m"

YEAR="${1:-}"
if ! [[ "$YEAR" =~ ^20[0-9]{2}$ ]]; then
  echo -e "${RED}Usage: $0 <year, e.g. 2027>${RESET}"
  exit 1
fi

cd "$(dirname "$0")"
DIR="y$YEAR"
if [ -e "$DIR" ]; then
  echo -e "${RED}$DIR already exists.${RESET}"
  exit 1
fi

mkdir -p "$DIR/.cargo"
cat >"$DIR/Cargo.toml" <<TOML
[package]
name = "$DIR"
version = "0.1.0"
edition = "2024"

[dependencies]
aoc.workspace = true
itertools.workspace = true
num-integer.workspace = true
num-traits.workspace = true
num-rational.workspace = true
rayon.workspace = true
rustc-hash.workspace = true

[[bin]]
name = "all"
path = "../aoc/all.rs"
TOML
cat >"$DIR/.cargo/config.toml" <<TOML
# Own target dir per year: every year has bins named 1_1, 2_1, ...
[build]
target-dir = "../target/$DIR"
TOML
echo -e "${GREEN}✓ Created $DIR/${RESET}"

python3 - "$DIR" <<'PY'
import re, sys
year = sys.argv[1]
text = open("Cargo.toml").read()
m = re.search(r'members\s*=\s*\[(.*?)\]', text, re.S)
members = re.findall(r'"([^"]+)"', m.group(1))
if year not in members:
    members.append(year)
members = ["aoc"] + sorted(x for x in members if x != "aoc")
new = "members = [" + ", ".join(f'"{x}"' for x in members) + "]"
open("Cargo.toml", "w").write(text[:m.start()] + new + text[m.end():])
print(f"\033[0;32m✓ Added {year} to the workspace members\033[0m")
PY

echo -e "${BOLD}${GREEN}🚀 Ready for $YEAR.${RESET} Next: ./gen_day.sh 1 $YEAR"
