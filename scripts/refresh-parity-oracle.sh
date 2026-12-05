#!/usr/bin/env bash
# Regenerates the reference numbers the parity tests compare against.
#
# The numbers come from scb-check, the tool that produces the SlopCodeBench
# verbosity and erosion scores. Rule findings are disabled because slopcheck
# ships its own rule catalog; only the language-independent counts are compared.
set -euo pipefail

SCB_CHECK_VERSION="0.2.0"
root="$(cd "$(dirname "$0")/.." && pwd)"
corpus="$root/tests/fixtures/parity"
expected="$root/tests/fixtures/parity-expected"

command -v uvx >/dev/null || {
  echo "error: uvx not found; install uv to refresh the parity oracle" >&2
  exit 2
}

run_oracle() {
  local name="$1" target="$2" status=0
  # scb-check exits 1 when it reports findings, which every corpus has.
  uvx "scb-check==$SCB_CHECK_VERSION" check --report --disable-sg "$target" \
    >"$expected/$name.json" || status=$?
  if [ "$status" -gt 1 ]; then
    echo "error: scb-check failed on $target with exit code $status" >&2
    exit "$status"
  fi
  printf '\n' >>"$expected/$name.json"
}

cd "$corpus"
for language in python javascript typescript rust; do
  run_oracle "$language" "$language"
done
run_oracle "all" "."
echo "scb-check $SCB_CHECK_VERSION" >"$expected/ORACLE_VERSION"
