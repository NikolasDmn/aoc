#!/usr/bin/env bash
# Run every day of one year. Usage: ./run_all.sh [year] [args for `all`...]
# Year defaults to the newest yYYYY folder.
set -euo pipefail
cd "$(dirname "$0")"
if [[ "${1:-}" =~ ^20[0-9]{2}$ ]]; then
  YEAR=$1
  shift
else
  YEAR=$(ls -d y20[0-9][0-9]/ | sort | tail -n 1 | tr -dc 0-9)
fi
cd "y$YEAR"
exec cargo run --release --quiet --bin all -- "$@"
