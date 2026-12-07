#!/usr/bin/env bash
# Runs one arm and one repetition of the pilot through the slop-code-bench harness.
# Usage: ./run.sh <control|treatment> <repetition> [extra slop-code arguments]
# Needs: HARNESS_DIR (a checkout of slop-code-bench at de70a47), SLOPCHECK_BIN_DIR
# (a directory holding the slopcheck 0.1.0 binary built for Debian trixie) and
# CLAUDE_CODE_OAUTH_TOKEN in the environment.
set -euo pipefail

arm="$1"
repetition="$2"
shift 2

pilot_dir="$(cd "$(dirname "$0")" && pwd)"
: "${HARNESS_DIR:?set HARNESS_DIR}"
: "${SLOPCHECK_BIN_DIR:?set SLOPCHECK_BIN_DIR}"
: "${CLAUDE_CODE_OAUTH_TOKEN:?set CLAUDE_CODE_OAUTH_TOKEN}"

case "$arm" in
  control|treatment) ;;
  *) echo "error: arm must be control or treatment, got '$arm'" >&2; exit 2 ;;
esac

environment_file="$(mktemp --suffix=.yaml)"
trap 'rm -f "$environment_file"' EXIT
sed "s|SLOPCHECK_BIN_DIR|$SLOPCHECK_BIN_DIR|" "$pilot_dir/environment.yaml" > "$environment_file"

cd "$HARNESS_DIR"
uv run --python 3.12 slop-code run \
  --agent claude_code \
  --model claude_code_oauth/opus-5 \
  --environment "$environment_file" \
  --prompt "$pilot_dir/prompts/$arm.jinja" \
  --problem code_search --problem mvvault --problem metric_transform_lang \
  --num-workers 3 \
  --no-live-progress \
  thinking=high version=2.1.337 \
  "save_dir=$pilot_dir/raw" "save_template=${arm}_rep${repetition}" \
  "$@"
