#!/usr/bin/env bash
# Fitness check: crates/rules stays pure and integer-only.
# Enforces docs/decisions/0003-pure-rules-crate.md and
# docs/decisions/0004-integer-only-rules-math.md.
# Usage: scripts/fitness/rules-crate-purity.sh [crate-dir]   (default: crates/rules)
set -euo pipefail

crate_dir="${1:-crates/rules}"
src_dir="$crate_dir/src"
failures=0

fail() {
  echo "::error::$1"
  failures=$((failures + 1))
}

if [[ ! -f "$crate_dir/Cargo.toml" ]]; then
  echo "::notice::$crate_dir not found; nothing to check yet."
  exit 0
fi

# ADR 0003: no [dependencies] or [build-dependencies] (dev-dependencies are fine).
# cargo metadata resolves workspace inheritance and target-specific tables.
deps=$(cargo metadata --format-version 1 --no-deps --manifest-path "$crate_dir/Cargo.toml" |
  jq -r --arg dir "$(cd "$crate_dir" && pwd)" '
    .packages[]
    | select(.manifest_path == ($dir + "/Cargo.toml"))
    | .dependencies[]
    | select(.kind != "dev")
    | "\(.name) (\(.kind // "normal"))"')
if [[ -n "$deps" ]]; then
  fail "ADR 0003: $crate_dir must have no dependencies, found: $(echo "$deps" | paste -sd, -). See docs/decisions/0003-pure-rules-crate.md"
fi

# Blank out string literals, then remove // comments, so text like "15.086"
# in a message or "f64" in a doc comment doesn't trip the checks.
strip_comments() { sed -E -e 's/"([^"\\]|\\.)*"/""/g' -e 's#//.*$##' "$1"; }

while IFS= read -r -d '' file; do
  code=$(strip_comments "$file")

  # ADR 0003: no I/O, clocks, threads, environment or processes.
  if hits=$(grep -nE '\bstd::(fs|net|time|thread|env|process|io)\b' <<<"$code"); then
    while IFS= read -r hit; do
      fail "ADR 0003: $file:${hit%%:*} uses I/O or global state: ${hit#*:}. See docs/decisions/0003-pure-rules-crate.md"
    done <<<"$hits"
  fi

  # ADR 0004: no floating point, including float literals like 1.0 or 2e3.
  if hits=$(grep -nE '\bf(32|64)\b|\b[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9]+)?\b|\b[0-9][0-9_]*[eE][+-]?[0-9]+\b' <<<"$code"); then
    while IFS= read -r hit; do
      fail "ADR 0004: $file:${hit%%:*} uses floating point: ${hit#*:}. See docs/decisions/0004-integer-only-rules-math.md"
    done <<<"$hits"
  fi
done < <(find "$src_dir" -name '*.rs' -print0 | sort -z)

if ((failures > 0)); then
  echo "Rules crate purity: $failures problem(s)."
  exit 1
fi
echo "Rules crate purity: OK ($crate_dir has no dependencies, no I/O and no floating point)."
