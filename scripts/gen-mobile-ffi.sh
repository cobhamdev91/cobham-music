#!/usr/bin/env bash
set -euo pipefail

# Generates native Swift (iOS) and Kotlin (Android) bindings for `crates/cobham-mobile-ffi`
# using `boltffi_cli` (v0.32.1).
#
# Usage:
#   ./scripts/gen-mobile-ffi.sh [swift|kotlin|all]

MODE="${1:-all}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE_DIR="${ROOT_DIR}/crates/cobham-mobile-ffi"

if ! command -v boltffi >/dev/null 2>&1; then
  echo "boltffi CLI not found. Install it with: cargo install boltffi_cli --version 0.32.1" >&2
  exit 1
fi

cd "${CRATE_DIR}"
case "${MODE}" in
  swift)
    boltffi generate swift
    ;;
  kotlin)
    boltffi generate kotlin
    ;;
  all)
    boltffi generate swift
    boltffi generate kotlin
    ;;
  *)
    echo "Usage: $0 [swift|kotlin|all]" >&2
    exit 2
    ;;
esac
