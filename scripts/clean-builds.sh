#!/usr/bin/env bash
# Clean stale Rust/Mobile local build outputs and GitHub Actions caches/artifacts.
# Safe by design: never deletes source files, build/appicon.png, git tags, or GitHub Releases.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DO_LOCAL=1
DO_CI=1
DO_CARGO_CACHE=0
DRY_RUN=0
KEEP_ARTIFACTS=6

usage() {
  cat <<'EOF'
Usage: scripts/clean-builds.sh [OPTIONS]

Options:
  --local              Clean local build directories only (target/, Android/iOS build outputs)
  --ci                 Clean stale GitHub Actions caches & old workflow artifacts only
  --all                Clean both local and GitHub Actions (default)
  --cargo-cache        Also clear ~/.cargo/registry/{src,cache}
  --keep-artifacts N   Number of newest GitHub Actions artifacts to keep (default: 6)
  --dry-run            Show what would be removed without deleting anything
  -h, --help           Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --local) DO_LOCAL=1; DO_CI=0 ;;
    --ci) DO_LOCAL=0; DO_CI=1 ;;
    --all) DO_LOCAL=1; DO_CI=1 ;;
    --cargo-cache) DO_CARGO_CACHE=1 ;;
    --keep-artifacts)
      shift
      KEEP_ARTIFACTS="${1:?Missing value for --keep-artifacts}"
      ;;
    --dry-run) DRY_RUN=1 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
  shift
done

cd "$ROOT_DIR"

if [[ "$DO_LOCAL" -eq 1 ]]; then
  echo "==> Local build cleanup (${ROOT_DIR})"
  # Note: root ./build/ only holds tracked build/appicon.png and is intentionally preserved.
  LOCAL_DIRS=(
    "target"
    "android/build"
    "android/app/build"
    "android/.gradle"
    "ios/build"
    "ios/Libs"
    "dist"
  )
  found_any=0
  for dir in "${LOCAL_DIRS[@]}"; do
    if [[ -e "$dir" ]]; then
      found_any=1
      size="$(du -sh "$dir" 2>/dev/null | awk '{print $1}')"
      if [[ "$DRY_RUN" -eq 1 ]]; then
        echo "  [dry-run] would remove ${dir} (${size})"
      else
        echo "  removing ${dir} (${size})..."
        rm -rf "$dir"
      fi
    fi
  done
  if [[ "$found_any" -eq 0 ]]; then
    echo "  Local build directories are already clean."
  fi

  if [[ "$DO_CARGO_CACHE" -eq 1 ]]; then
    for cdir in "$HOME/.cargo/registry/src" "$HOME/.cargo/registry/cache"; do
      if [[ -d "$cdir" ]]; then
        size="$(du -sh "$cdir" 2>/dev/null | awk '{print $1}')"
        if [[ "$DRY_RUN" -eq 1 ]]; then
          echo "  [dry-run] would remove ${cdir} (${size})"
        else
          echo "  removing ${cdir} (${size})..."
          rm -rf "$cdir"
        fi
      fi
    done
  fi
fi

if [[ "$DO_CI" -eq 1 ]]; then
  echo "==> GitHub Actions cache & artifact cleanup"
  if ! command -v gh >/dev/null 2>&1; then
    echo "  Skipping CI cleanup: 'gh' CLI not found."
    exit 0
  fi
  if ! gh auth status >/dev/null 2>&1; then
    echo "  Skipping CI cleanup: 'gh' CLI is not authenticated."
    exit 0
  fi

  REPO="$(gh repo view --json nameWithOwner --jq '.nameWithOwner')"
  DRY_RUN="$DRY_RUN" KEEP_ARTIFACTS="$KEEP_ARTIFACTS" REPO="$REPO" python3 - <<'PY'
import json
import os
import subprocess

dry_run = os.environ["DRY_RUN"] == "1"
keep_artifacts = int(os.environ["KEEP_ARTIFACTS"])
repo = os.environ["REPO"]

# 1. Prune stale/duplicate Actions caches (keep single newest per active family)
raw_caches = subprocess.check_output(
    ["gh", "cache", "list", "--repo", repo, "--limit", "100", "--json", "id,key,sizeInBytes,createdAt"],
    text=True,
)
caches = json.loads(raw_caches)
total_before = sum(c["sizeInBytes"] for c in caches)

def family_of(key: str) -> str:
    if key.startswith("v0-rust-desktop-checks-checks-"):
        return "OBSOLETE"
    for prefix in (
        "v0-rust-desktop-checks-v2-",
        "v0-rust-desktop-release-linux-amd64-",
        "v0-rust-desktop-release-windows-amd64-",
        "v0-rust-desktop-release-darwin-arm64-",
        "v0-rust-desktop-release-darwin-amd64-",
        "v0-rust-android-jni-",
        "v0-rust-ios-arm64-",
        "gradle-home-v1|",
        "gradle-dependencies-v1-",
        "gradle-transforms-v1-",
        "gradle-generated-gradle-jars-v1-",
        "gradle-kotlin-dsl-v1-",
        "gradle-groovy-dsl-v1-",
        "gradle-instrumented-jars-v1-",
    ):
        if key.startswith(prefix):
            return prefix
    return f"KEEP:{key}"

groups = {}
stale_caches = []
for c in caches:
    fam = family_of(c["key"])
    if fam == "OBSOLETE":
        stale_caches.append(c)
    else:
        groups.setdefault(fam, []).append(c)

for fam, items in groups.items():
    items.sort(key=lambda x: x["createdAt"], reverse=True)
    stale_caches.extend(items[1:])

freed_caches = 0
deleted_caches = 0
for c in stale_caches:
    if dry_run:
        print(f"  [dry-run] would delete cache {c['id']} ({c['sizeInBytes']/1048576:.1f} MiB): {c['key']}")
        freed_caches += c["sizeInBytes"]
        deleted_caches += 1
    else:
        r = subprocess.run(["gh", "cache", "delete", str(c["id"]), "--repo", repo], capture_output=True)
        if r.returncode == 0:
            freed_caches += c["sizeInBytes"]
            deleted_caches += 1

verb = "would delete" if dry_run else "deleted"
print(
    f"  Caches: {verb} {deleted_caches}/{len(caches)} "
    f"({freed_caches/1048576:.1f} MiB; before {total_before/1048576:.1f} MiB -> after {(total_before-freed_caches)/1048576:.1f} MiB)"
)

# 2. Prune old workflow artifacts (keep newest N)
raw_arts = subprocess.check_output(
    [
        "gh", "api", "--paginate",
        f"repos/{repo}/actions/artifacts?per_page=100",
        "--jq", ".artifacts[] | {id, name, size: .size_in_bytes, created: .created_at, expired}",
    ],
    text=True,
)
arts = [json.loads(line) for line in raw_arts.splitlines() if line.strip()]
arts.sort(key=lambda x: x["created"], reverse=True)
old_arts = [a for a in arts[keep_artifacts:] if not a["expired"]]

freed_arts = 0
deleted_arts = 0
for a in old_arts:
    if dry_run:
        freed_arts += a["size"]
        deleted_arts += 1
    else:
        r = subprocess.run(
            ["gh", "api", "--method", "DELETE", f"repos/{repo}/actions/artifacts/{a['id']}"],
            capture_output=True,
        )
        if r.returncode == 0:
            freed_arts += a["size"]
            deleted_arts += 1

print(f"  Artifacts: {verb} {deleted_arts} old artifacts (kept newest {keep_artifacts}; {freed_arts/1048576:.1f} MiB)")
PY
fi

