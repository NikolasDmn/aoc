#!/usr/bin/env bash
# Scaffold an Advent of Code day: input, sample, part1.rs/part2.rs, Cargo bins.
#
# Setup: put your session cookie in a file named .session next to this script.
# Edit USER_AGENT below: AoC asks automated clients to identify themselves.
set -euo pipefail

SESSION_FILE=".session"
USER_AGENT="github.com/YOUR_USER/aoc by you@example.com"

GREEN="\033[0;32m"
BLUE="\033[0;34m"
RED="\033[0;31m"
YELLOW="\033[0;33m"
BOLD="\033[1m"
RESET="\033[0m"

# 1. Arguments
usage() {
  echo -e "${RED}Usage: $0 <day 1-25> [year]${RESET}"
  echo "Example: $0 6        (year: the yYYYY folder you are in, else the newest one)"
  echo "         $0 6 2025"
  exit 1
}
[ $# -ge 1 ] && [ $# -le 2 ] || usage
[[ "$1" =~ ^[0-9]+$ ]] && ((10#$1 >= 1 && 10#$1 <= 25)) || usage
DAY_INT=$((10#$1))
DAY_PAD=$(printf "%02d" "$DAY_INT")
DIR="./$DAY_PAD"

# 2. Year: argument, else the yYYYY folder we are in, else the newest yYYYY
ROOT="$(cd "$(dirname "$0")" && pwd)"
SESSION_FILE="$ROOT/$SESSION_FILE"
if [ $# -eq 2 ]; then
  [[ "$2" =~ ^20[0-9]{2}$ ]] || usage
  YEAR=$2
elif [[ "$(pwd)/" =~ ^$ROOT/y(20[0-9]{2})/ ]]; then
  YEAR=${BASH_REMATCH[1]}
else
  YEAR=$(ls -d "$ROOT"/y20[0-9][0-9]/ 2>/dev/null | sort | tail -n 1 | grep -oE '20[0-9]{2}' || true)
  [ -n "$YEAR" ] || {
    echo -e "${RED}No yYYYY folder. Run ./new_year.sh first.${RESET}"
    exit 1
  }
fi
[ -d "$ROOT/y$YEAR" ] || {
  echo -e "${RED}No folder y$YEAR. Run ./new_year.sh $YEAR first.${RESET}"
  exit 1
}
cd "$ROOT/y$YEAR"
echo -e "${BLUE}📅 Year: ${BOLD}$YEAR${RESET} (y$YEAR/)"

# 3. Session cookie (optional)
COOKIE=""
if [ -f "$SESSION_FILE" ]; then
  COOKIE=$(tr -d '\n\r ' <"$SESSION_FILE")
  [[ "$COOKIE" == session=* ]] || COOKIE="session=$COOKIE"
fi

# fetch <url> [curl args...]: GET with our User-Agent and, if present, the cookie
fetch() {
  local url=$1
  shift
  if [ -n "$COOKIE" ]; then
    curl -sS -A "$USER_AGENT" --cookie "$COOKIE" "$@" "$url"
  else
    curl -sS -A "$USER_AGENT" "$@" "$url"
  fi
}

echo -e "${BLUE}${BOLD}🎄 Scaffolding Day $DAY_PAD ($YEAR)...${RESET}"
mkdir -p "$DIR"

# 4. Real input (needs the session cookie)
if [ -s "$DIR/input.txt" ]; then
  echo -e "${GREEN}✓ Input already exists.${RESET}"
elif [ -z "$COOKIE" ]; then
  echo -e "${RED}⚠️  No $SESSION_FILE found. Created empty input.txt.${RESET}"
  touch "$DIR/input.txt"
else
  echo -e "${BLUE}⬇️  Downloading input...${RESET}"
  STATUS=$(fetch "https://adventofcode.com/$YEAR/day/$DAY_INT/input" \
    -o "$DIR/input.txt" -w '%{http_code}' || true)
  case "$STATUS" in
  200) echo -e "${GREEN}✓ Input downloaded.${RESET}" ;;
  404) echo -e "${RED}💀 HTTP 404: puzzle not unlocked yet, or wrong year ($YEAR).${RESET}" ;;
  400 | 401 | 403) echo -e "${RED}💀 HTTP $STATUS: check your session cookie.${RESET}" ;;
  *) echo -e "${RED}💀 Download failed (HTTP ${STATUS:-none}).${RESET}" ;;
  esac
  # Keep an empty file so include_str! still compiles; a later run retries.
  [ "$STATUS" = "200" ] || : >"$DIR/input.txt"
fi

# 5. Sample: first <pre><code> block of the puzzle page (cookie sent so the
#    page includes part 2 once you have unlocked it)
if [ -s "$DIR/sample.txt" ]; then
  echo -e "${GREEN}✓ Sample already exists.${RESET}"
else
  echo -e "${BLUE}🕵️  Scraping sample from the problem page...${RESET}"
  if PAGE_HTML=$(fetch "https://adventofcode.com/$YEAR/day/$DAY_INT") &&
    SAMPLE=$(python3 -c '
import html, re, sys
m = re.search(r"<pre><code>(.*?)</code></pre>", sys.stdin.read(), re.DOTALL)
if not m:
    sys.exit(1)
print(html.unescape(m.group(1)).strip())
' <<<"$PAGE_HTML") && [ -n "$SAMPLE" ]; then
    printf '%s\n' "$SAMPLE" >"$DIR/sample.txt"
    echo -e "${GREEN}✓ Sample scraped (first lines below, check it is the right block):${RESET}"
    head -n 3 "$DIR/sample.txt" | sed 's/^/    /'
  else
    echo -e "${YELLOW}⚠️  Could not auto-detect sample. Created empty file.${RESET}"
    : >"$DIR/sample.txt"
  fi
fi

# 6. Code + Cargo bins
read -r -d '' TEMPLATE <<'EOT' || true
use aoc::prelude::*;

type Answer = usize;
const EXPECTED: Answer = 0;

fn solve(_input: &str) -> Res<Answer> {
    Ok(0)
}

aoc::solution!(EXPECTED, solve);
EOT

for PART in 1 2; do
  FILE="$DIR/part$PART.rs"
  BIN_NAME="${DAY_INT}_${PART}"

  if [ -f "$FILE" ]; then
    echo -e "${GREEN}✓ $FILE already exists. Skipping.${RESET}"
  else
    printf '%s\n' "$TEMPLATE" >"$FILE"
    echo -e "${GREEN}✓ Created $FILE${RESET}"
  fi

  if grep -q "name = \"$BIN_NAME\"" Cargo.toml; then
    echo -e "${GREEN}✓ Binary $BIN_NAME already in Cargo.toml${RESET}"
  else
    printf '\n[[bin]]\nname = "%s"\npath = "%s/part%s.rs"\n' \
      "$BIN_NAME" "$DAY_PAD" "$PART" >>Cargo.toml
    echo -e "${BLUE}➕ Added binary $BIN_NAME to Cargo.toml${RESET}"
  fi
done

echo -e "${BOLD}${GREEN}🚀 Ready. Run (in y$YEAR/): cargo r ${DAY_INT}_1 -- --sample${RESET}"
echo -e "${BLUE}   Live reload: cargo r ${DAY_INT}_1 -- --watch   |   all samples: cargo test${RESET}"

