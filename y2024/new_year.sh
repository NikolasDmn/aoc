#!/usr/bin/env bash
# Start a new Advent of Code year: create branch <year> from the current
# branch, delete every day folder (NN/) and every day binary (N_P) from
# Cargo.toml. Other binaries (like `all`) and the library stay.
#
# Usage: ./new_year.sh <year> [-y]
set -euo pipefail

GREEN="\033[0;32m"
BLUE="\033[0;34m"
RED="\033[0;31m"
YELLOW="\033[0;33m"
BOLD="\033[1m"
RESET="\033[0m"

YES=0
YEAR=""
for arg in "$@"; do
  case "$arg" in
  -y | --yes) YES=1 ;;
  *) YEAR="$arg" ;;
  esac
done

if ! [[ "$YEAR" =~ ^20[0-9]{2}$ ]]; then
  echo -e "${RED}Usage: $0 <year, e.g. 2027> [-y]${RESET}"
  exit 1
fi

git rev-parse --is-inside-work-tree >/dev/null 2>&1 || {
  echo -e "${RED}Not inside a git repository.${RESET}"
  exit 1
}
cd "$(git rev-parse --show-toplevel)"
[ -f Cargo.toml ] || {
  echo -e "${RED}No Cargo.toml in $(pwd).${RESET}"
  exit 1
}

if git show-ref --verify --quiet "refs/heads/$YEAR"; then
  echo -e "${RED}Branch $YEAR already exists.${RESET}"
  exit 1
fi

# Tracked changes would get mixed into the new branch.
if ! git diff --quiet || ! git diff --cached --quiet; then
  echo -e "${RED}Uncommitted changes. Commit or stash them first.${RESET}"
  exit 1
fi

# Day folders: two digits, like 03/ or 25/
DAYS=()
for d in [0-9][0-9]/; do
  [ -d "$d" ] && DAYS+=("${d%/}")
done

echo -e "${BLUE}${BOLD}🎄 New year: $YEAR${RESET}"
echo "   branch from : $(git branch --show-current)"
echo "   delete dirs : ${DAYS[*]:-none}"
echo "   Cargo.toml  : remove all [[bin]] named N_P"

# input.txt is gitignored, so it is not recoverable from git.
if [ "${#DAYS[@]}" -gt 0 ] && [ "$YES" -eq 0 ]; then
  echo -e "${YELLOW}⚠️  Untracked files in those folders (input.txt, ...) are deleted for good.${RESET}"
  echo -e "${YELLOW}   They stay on the old branch only if tracked.${RESET}"
  read -r -p "Continue? [y/N] " reply
  [[ "$reply" =~ ^[Yy]$ ]] || {
    echo "Aborted."
    exit 1
  }
fi

git switch -c "$YEAR"
echo -e "${GREEN}✓ On branch $YEAR${RESET}"

for d in "${DAYS[@]:-}"; do
  [ -n "$d" ] || continue
  git rm -rq --ignore-unmatch -- "$d"
  rm -rf -- "$d"
done
echo -e "${GREEN}✓ Deleted ${#DAYS[@]} day folder(s)${RESET}"

python3 - <<'PY'
import re

text = open("Cargo.toml").read()
lines = text.splitlines(keepends=True)

# Split into sections: each starts at a line beginning with '['.
sections, cur = [], []
for line in lines:
    if line.startswith("[") and cur:
        sections.append(cur)
        cur = []
    cur.append(line)
if cur:
    sections.append(cur)

kept, removed = [], []
for sec in sections:
    if sec[0].strip() == "[[bin]]":
        m = re.search(r'^name\s*=\s*"(\d+_\d+)"', "".join(sec), re.M)
        if m:
            removed.append(m.group(1))
            continue
    kept.append("".join(sec))

out = "".join(kept).rstrip("\n") + "\n"
open("Cargo.toml", "w").write(out)
print(f"\033[0;32m✓ Removed {len(removed)} binary entries from Cargo.toml\033[0m")
PY

echo -e "${BOLD}${GREEN}🚀 Ready for $YEAR. Review with 'git status', then commit.${RESET}"
echo "   Next: ./get_day.sh 1"
