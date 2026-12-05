#!/usr/bin/env bash
# Compares slopcheck with scb-check on a real source tree.
#
# Usage: scripts/compare-with-oracle.sh DIRECTORY
#
# Only files both tools understand are compared, so the tree is first copied
# without the rest. Prints one line per count and exits 1 when any differs.
set -euo pipefail

SCB_CHECK_VERSION="0.2.0"
source_dir="${1:?usage: compare-with-oracle.sh DIRECTORY}"
root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

rsync -a --prune-empty-dirs \
  --exclude='.git/' --exclude='node_modules/' --exclude='target/' --exclude='vendor/' \
  --exclude='.venv/' --exclude='venv/' --exclude='env/' --exclude='.env/' \
  --exclude='build/' --exclude='dist/' --exclude='site-packages/' --exclude='__pycache__/' \
  --exclude='.mypy_cache/' --exclude='.pytest_cache/' --exclude='.ruff_cache/' --exclude='.tox/' \
  --include='*/' --include='*.py' --include='*.pyw' --include='*.rs' \
  --include='*.js' --include='*.mjs' --include='*.cjs' --include='*.ts' \
  --exclude='*' "$source_dir"/ "$work/tree"/

cargo build --quiet --release --manifest-path "$root/Cargo.toml"
cd "$work"
status=0
uvx "scb-check==$SCB_CHECK_VERSION" check --report --disable-sg --include-all tree \
  >oracle.json 2>oracle.log || status=$?
if [ "$status" -gt 1 ]; then
  cat oracle.log >&2
  exit "$status"
fi
"$root/target/release/slopcheck" check --format json --no-rules --no-gitignore tree \
  >ours.json 2>ours.log

python3 -I - oracle.json ours.json <<'PY'
import json, sys

oracle = json.load(open(sys.argv[1]))
ours = json.load(open(sys.argv[2]))
measured = {**ours["summary"], **ours["scores"]}
fields = [
    "files_scanned", "syntax_node_count", "total_loc", "clone_loc",
    "total_functions", "high_cc_functions", "high_cog_functions",
    "total_mass", "high_cc_mass", "total_cog_mass", "high_cog_mass",
    "erosion", "cog_erosion",
]
# Verbosity is left out: scb-check keeps its Python `trivial-wrapper` rule on
# even with rule matching disabled. Clone lines and source lines, the parts of
# verbosity both tools share, are compared above.
different = 0
for field in fields:
    wanted, got = oracle[field], measured[field]
    same = abs(wanted - got) < 1e-6
    different += not same
    print(f"{'ok  ' if same else 'DIFF'} {field:20} scb-check={wanted} slopcheck={got}")
sys.exit(1 if different else 0)
PY
