#!/usr/bin/env bash
set -euo pipefail

# Cargo rejects --doc when every package is binary-only.
metadata=$(cargo metadata --locked --format-version 1 --no-deps)
if jq -e 'any(.packages[].targets[]; .doctest)' <<< "$metadata" >/dev/null; then
  cargo test --locked --workspace --all-features --doc
else
  echo "No doctest targets in this workspace."
fi
