#!/usr/bin/env bash
# Keep builds below manganis-core 0.7.10's 256-byte ConstStr path limit.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
if [[ "$ROOT" == "${ARIADYNE_MIRROR_ROOT_ACTIVE:-}" ]]; then
  ROOT="${ARIADYNE_SOURCE_ROOT:?missing source root for nested mirror}"
fi
HASH="$(printf '%s' "$ROOT" | sha256sum | cut -c1-8)"
MIRROR_ROOT="$(realpath -m "${ARIADYNE_MIRROR_ROOT:-$HOME/.cache/cojeev}")"
MIRROR="$MIRROR_ROOT/m-$HASH"
LOCK="$MIRROR_ROOT/.m-$HASH.lock"
MAX_GB="${ARIADYNE_MIRROR_MAX_GB:-32}"
MAX_AGE="${ARIADYNE_MIRROR_MAX_AGE_DAYS:-7}"
MIN_IDLE="${ARIADYNE_MIRROR_MIN_IDLE_SECS:-3600}"

case "${1:-}" in
  --path) printf '%s\n' "$MIRROR"; exit 0 ;;
  --help|-h)
    cat <<'EOF'
Usage:
  tools/mirror.sh [command...]           sync and run in the mirror (default: just check)
  tools/mirror.sh --no-sync [command...] reuse a previously synced mirror
  tools/mirror.sh --path                 print the mirror path without syncing
  tools/mirror.sh --status               inspect lock, disk usage and retention without changes
  tools/mirror.sh --prune-target         remove only this mirror's target/ when idle
  tools/mirror.sh --clean                remove this mirror when idle
  tools/mirror.sh --help, -h             print this usage message

Retention: ARIADYNE_MIRROR_MAX_GB=32, ARIADYNE_MIRROR_MAX_AGE_DAYS=7,
ARIADYNE_MIRROR_MIN_IDLE_SECS=3600. Set ARIADYNE_MIRROR_DISABLE_GC=1 to disable.
EOF
    exit 0 ;;
esac

mirror_error() { printf 'mirror: %s\n' "$*" >&2; exit 1; }
command -v flock >/dev/null || mirror_error 'flock is required (install util-linux)'
for limit in "$MAX_GB" "$MAX_AGE" "$MIN_IDLE"; do
  [[ "$limit" =~ ^[0-9]+([.][0-9]+)?$ ]] || mirror_error "invalid retention limit: $limit"
done

# Python handles JSON, arbitrary path names, and non-blocking flock probes.
mirror_cache() {
  python3 - "$1" "$ROOT" "$MIRROR" "$HASH" "$MAX_GB" "$MAX_AGE" "$MIN_IDLE" <<'PY'
from datetime import datetime, timezone
from fcntl import flock, LOCK_EX, LOCK_NB
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

mode, source, active, key = sys.argv[1:5]
max_gb, max_age, min_idle = map(float, sys.argv[5:])
active = Path(active)
now = time.time()
marker = ".ariadyne-mirror.json"

def timestamp(epoch):
    try:
        return datetime.fromtimestamp(int(epoch), timezone.utc).isoformat()
    except (ValueError, OverflowError, OSError):
        return "unknown"

def metadata(directory):
    path = directory / marker
    if path.is_file() and not path.is_symlink():
        try:
            data = json.loads(path.read_text())
            if isinstance(data, dict):
                return data
        except (ValueError, OSError):
            pass
    return {}

if mode in ("sync", "reuse"):
    if mode == "reuse":
        data = metadata(active)
        if (data.get("sourceRoot") != source or data.get("hash") != key
                or not (active / "tools/mirror.sh").is_file()):
            sys.exit(f"mirror: {active} has not been synced for {source}")
    with tempfile.NamedTemporaryFile("w", dir=active, delete=False) as out:
        json.dump(dict(sourceRoot=source, hash=key, lastUsedEpoch=int(now), updatedAt=timestamp(now)), out)
    os.replace(out.name, active / marker)
    sys.exit()

def mirrors():
    for directory in active.parent.glob("m-*"):
        if not directory.is_symlink() and directory.is_dir() and not directory.is_mount():
            yield directory

def lock_path(directory):
    return directory.with_name(f".{directory.name}.lock")

def last_used(data, mtime):
    epoch = data.get("lastUsedEpoch")
    return epoch if type(epoch) in (int, float) and epoch >= 0 else mtime

if mode == "status":
    state = "idle"
    lock = lock_path(active)
    if lock.is_symlink() or (lock.exists() and not lock.is_file()):
        state = "unknown"
    elif lock.exists():
        try:
            with lock.open("rb") as handle:
                flock(handle, LOCK_EX | LOCK_NB)
        except BlockingIOError:
            state = "held"
        except OSError:
            state = "unknown"
    print(f"Checkout: {source}\nMirror: {active}\nLock: {state}")
    target = active / "target"
    size = "absent"
    if not active.is_symlink() and target.is_dir():
        result = subprocess.run(["du", "-shx", target], stdout=subprocess.PIPE)
        size = result.stdout.split()[0].decode() if result.returncode == 0 else "unknown"
    print("target/:", size)
    print(f"ARIADYNE_MIRROR_MAX_GB={max_gb:g} ARIADYNE_MIRROR_MAX_AGE_DAYS={max_age:g} "
          f"ARIADYNE_MIRROR_MIN_IDLE_SECS={min_idle:g}")
    entries = sorted(mirrors())
    sizes = {}
    total = "0"
    if entries:
        usage = subprocess.run(["du", "-shx", "-c", "-0", *entries], stdout=subprocess.PIPE).stdout
        *rows, summary = usage.rstrip(b"\0").split(b"\0")
        total = summary.split()[0].decode()
        for row in rows:
            size, path = os.fsdecode(row).split("\t", 1)
            sizes[path] = size
    print(f"Mirrors: {len(entries)}  Total: {total}")
    print("Mirror\tSize\tLast used (UTC)\tsourceRoot")
    for directory in entries:
        data = metadata(directory)
        try:
            used = last_used(data, directory.stat().st_mtime)
        except FileNotFoundError:
            continue
        print(f"{directory.name}\t{sizes.get(str(directory), '?')}\t{timestamp(used)}\t{data.get('sourceRoot', '-')}")
    sys.exit()

if mode != "gc":
    sys.exit("mirror: invalid cache operation")

def owned_marker(directory):
    data = metadata(directory)
    expected_hash = directory.name[2:] if directory.name.startswith("m-") else ""
    source_root = data.get("sourceRoot")
    epoch = data.get("lastUsedEpoch")
    if (
        not expected_hash
        or data.get("hash") != expected_hash
        or not isinstance(source_root, str)
        or not source_root.startswith("/")
        or type(epoch) not in (int, float)
        or epoch < 0
    ):
        return None
    return data

SKIP_TARGET_DIRS = frozenset({
    "deps", "build", "incremental", ".fingerprint",
    "doc", "examples", "bundles", "dx", "tmp",
})

def iter_target_probe_dirs(target):
    yield target
    for child in target.iterdir():
        if child.is_symlink() or not child.is_dir() or child.name in SKIP_TARGET_DIRS:
            continue
        yield child
        for grandchild in child.iterdir():
            if grandchild.is_symlink() or not grandchild.is_dir() or grandchild.name in SKIP_TARGET_DIRS:
                continue
            yield grandchild
            for greatgrandchild in grandchild.iterdir():
                if (greatgrandchild.is_symlink() or not greatgrandchild.is_dir()
                        or greatgrandchild.name in SKIP_TARGET_DIRS):
                    continue
                yield greatgrandchild

def has_active_cargo_lock(directory):
    target = directory / "target"
    if target.is_symlink() or not target.is_dir():
        return False
    lock_names = (".cargo-lock", ".cargo-build-lock")
    try:
        probe_dirs = list(iter_target_probe_dirs(target))
    except OSError:
        return True
    for probe_dir in probe_dirs:
        for name in lock_names:
            candidate = probe_dir / name
            if candidate.is_symlink():
                return True
            if not candidate.is_file():
                continue
            try:
                with candidate.open("rb") as handle:
                    flock(handle, LOCK_EX | LOCK_NB)
            except BlockingIOError:
                return True
            except FileNotFoundError:
                continue
            except OSError:
                return True
    return False

def latest_activity(directory, used):
    latest = max(used, directory.stat().st_mtime)
    target = directory / "target"
    if not target.is_symlink() and target.is_dir():
        try:
            for probe_dir in iter_target_probe_dirs(target):
                latest = max(latest, probe_dir.stat().st_mtime)
        except OSError:
            return now
    return latest

def eligible(directory):
    if directory == active or directory.name.endswith(".lock") or Path(source).is_relative_to(directory):
        return None
    data = owned_marker(directory)
    if data is None or data.get("sourceRoot") == source:
        return None
    if has_active_cargo_lock(directory):
        return None
    used = data["lastUsedEpoch"]
    if now - latest_activity(directory, used) >= min_idle:
        return used
    return None

def prune(directory, used):
    lock = lock_path(directory)
    if lock.is_symlink() or (lock.exists() and not lock.is_file()):
        return False
    try:
        with lock.open("a") as handle:
            flock(handle, LOCK_EX | LOCK_NB)
            # A writer may have refreshed this mirror since the LRU scan.
            if directory.is_symlink() or directory.is_mount() or eligible(directory) != used:
                return False
            subprocess.run(["rm", "-rf", "--one-file-system", "--", directory], check=True)
            return True
    except OSError:
        return False

remaining = []
candidates = []
for directory in mirrors():
    try:
        used = eligible(directory)
    except FileNotFoundError:
        continue
    if used is not None:
        if now - used > max_age * 86400 and prune(directory, used):
            continue
        candidates.append((used, directory))
    remaining.append(directory)

# Avoid walking warm target trees when no mirror can be evicted.
if candidates:
    sizes = {}
    for directory in remaining:
        result = subprocess.run(["du", "-sk", "-x", directory], stdout=subprocess.PIPE)
        if result.returncode == 0:
            sizes[directory] = int(result.stdout.split()[0])
    total = sum(sizes.values())
    for used, directory in sorted(candidates):
        if total <= max_gb * 1024 * 1024:
            break
        if directory in sizes and prune(directory, used):
            total -= sizes[directory]
PY
}

if [[ "${1:-}" == --status ]]; then
  mirror_cache status
  exit 0
fi

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export ARIADYNE_SOURCE_ROOT="$ROOT"
export ARIADYNE_MIRROR_ROOT="$MIRROR_ROOT"
[[ ! -L "$MIRROR" && ! -L "$LOCK" ]] || mirror_error 'refusing a symlinked mirror or lock'
if [[ "$MIRROR/" == "$ROOT/"* || "$ROOT/" == "$MIRROR/"* ]]; then
  mirror_error 'source and mirror directories must not overlap'
fi
mode=sync
if [[ "${1:-}" == --no-sync ]]; then
  mode=reuse
  shift
fi
if [[ "${ARIADYNE_MIRROR_ROOT_ACTIVE:-}" == "$MIRROR" ]]; then
  case "${1:-}" in
    --clean|--prune-target) mirror_error 'cannot remove a mirror from its own running command' ;;
  esac
  mode=reuse
else
  mkdir -p "$MIRROR_ROOT"
  exec 9>>"$LOCK"
  if [[ "$mode" == sync ]]; then
    flock -x 9
    case "${1:-}" in
      --clean|--prune-target)
        path="$MIRROR"
        if [[ "$1" == --prune-target ]]; then path="$MIRROR/target"; fi
        rm -rf --one-file-system -- "$path"
        printf 'removed %s\n' "$path"
        exit 0 ;;
    esac
    mkdir -p "$MIRROR"
    # An interrupted rsync must not leave a reusable partial checkout.
    rm -f "$MIRROR/.ariadyne-mirror.json"
    # An edit made during the previous build can predate Cargo’s fingerprint in this mirror.
    rsync -a --checksum --no-times --delete \
      --exclude='/.git' --exclude='/target' --exclude='/upstream' \
      --exclude='/docs/visual-comparison/runs/' --exclude='/docs/visual-comparison/screenshots/' \
      --exclude='/tools/node_modules' --exclude='/.ariadyne-mirror.json' \
      "$ROOT/" "$MIRROR/"
    # Never symlink tools/node_modules: npm ci follows symlinks and wipes the source checkout.
    if [[ -L "$MIRROR/tools/node_modules" ]]; then
      rm -f "$MIRROR/tools/node_modules"
    fi
    if [[ -d "$ROOT/upstream" && ! -e "$MIRROR/upstream" && ! -L "$MIRROR/upstream" ]]; then
      ln -s "$ROOT/upstream" "$MIRROR/upstream"
    fi
    mirror_cache sync
  fi
  flock -s 9
fi

if [[ "$mode" == reuse ]]; then
  mirror_cache reuse
elif [[ ! -f "$MIRROR/.ariadyne-mirror.json" ]]; then
  # Linux can briefly release the lock while converting exclusive to shared.
  mirror_error 'mirror was cleaned or invalidated during lock conversion'
fi
export ARIADYNE_MIRROR_ROOT_ACTIVE="$MIRROR"
if [[ "$mode" == sync && "${ARIADYNE_MIRROR_DISABLE_GC:-}" != 1 && ! -L "$MIRROR_ROOT/.cache-gc.lock" ]]; then
  (
    flock -n -x 8 || exit 0
    mirror_cache gc
  ) 8>>"$MIRROR_ROOT/.cache-gc.lock"
fi

cd "$MIRROR"
if [[ -d target ]] && du -sk -x target 2>/dev/null | awk -v max="$MAX_GB" '{exit !($1 > max * 1048576)}'; then
  printf 'warning: mirror target/ exceeds %s GiB. Run just mirror --prune-target to reclaim disk.\n' "$MAX_GB" >&2
fi
if (( $# == 0 )); then set -- just check; fi
# Keep the lock in this wrapper without leaking it to background daemons.
"$@" 9>&-
