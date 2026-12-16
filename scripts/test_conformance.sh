#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
PROGRAM_DIR="tests/conformance/programs"
EXPECTED_DIR="tests/conformance/expected"
count=0
for source in "$PROGRAM_DIR"/*.qv; do
  name="$(basename "$source" .qv)"
  expected="$EXPECTED_DIR/$name.out"
  if [[ ! -f "$expected" ]]; then
    echo "missing expected output: $expected" >&2
    exit 1
  fi
  actual="$(mktemp)"
  trap 'rm -f "$actual"' EXIT
  cargo run --quiet --locked -- "$source" > "$actual"
  if ! diff -u "$expected" "$actual"; then
    echo "FAIL: $name" >&2
    exit 1
  fi
  rm -f "$actual"
  trap - EXIT
  count=$((count + 1))
  echo "PASS: $name"
done
echo "Conformance programs passed: $count"
