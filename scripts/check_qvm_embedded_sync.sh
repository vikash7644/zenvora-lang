#!/usr/bin/env bash
set -euo pipefail

modules=(
  codec.rs
  environment.rs
  error.rs
  gas.rs
  instruction.rs
  limits.rs
  stack.rs
  value.rs
  verifier.rs
  vm.rs
)

for module in "${modules[@]}"; do
  source="qvm-core/src/$module"
  embedded="src/qvm_core_embedded/$module"
  if ! cmp -s "$source" "$embedded"; then
    echo "QVM embedded source is out of sync: $module" >&2
    diff -u "$source" "$embedded" || true
    exit 1
  fi
done

echo "QVM embedded source copies are synchronized."
