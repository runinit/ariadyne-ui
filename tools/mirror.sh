#!/usr/bin/env bash
# Sync the repository into a short path under ~/.cache/cojeev/ so builds and
# parity runs stay below manganis-core 0.7.10's 256-byte ConstStr path limit.
# Usage:
#   tools/mirror.sh <command...>   # sync and execute <command...> in the mirror
#   tools/mirror.sh --path         # print the mirror path without syncing
#   tools/mirror.sh --prune-target # remove this mirror's target/ directory
#   tools/mirror.sh --clean        # remove this checkout's mirror directory
#   tools/mirror.sh --help         # print this usage message
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
HASH="$(printf '%s' "$ROOT" | sha256sum | cut -c1-8)"
MIRROR_ROOT="${ARIADYNE_MIRROR_ROOT:-$HOME/.cache/cojeev}"
MIRROR="$MIRROR_ROOT/m-$HASH"

case "${1:-}" in
  --path)
    printf '%s\n' "$MIRROR"
    exit 0
    ;;
  --prune-target)
    rm -rf "$MIRROR/target"
    printf 'removed %s/target\n' "$MIRROR"
    exit 0
    ;;
  --clean)
    rm -rf "$MIRROR"
    printf 'removed %s\n' "$MIRROR"
    exit 0
    ;;
  --help|-h)
    cat <<'EOF'
Usage:
  tools/mirror.sh <command...>   sync and execute <command...> in the mirror
  tools/mirror.sh --path         print the mirror path without syncing
  tools/mirror.sh --prune-target remove this mirror's target/ directory
  tools/mirror.sh --clean        remove this checkout's mirror directory
  tools/mirror.sh --help         print this usage message
EOF
    exit 0
    ;;
esac

if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

mkdir -p "$MIRROR"
rsync -a --delete \
  --exclude='/.git' \
  --exclude='/target' \
  --exclude='/upstream' \
  --exclude='/tools/node_modules' \
  "$ROOT/" "$MIRROR/"

if [ -d "$ROOT/upstream" ] && [ ! -e "$MIRROR/upstream" ]; then
  ln -s "$ROOT/upstream" "$MIRROR/upstream"
fi
if [ -d "$ROOT/tools/node_modules" ] && [ ! -e "$MIRROR/tools/node_modules" ]; then
  mkdir -p "$MIRROR/tools"
  ln -s "$ROOT/tools/node_modules" "$MIRROR/tools/node_modules"
fi

cd "$MIRROR"
if [ -d "$MIRROR/target" ] && target_kb="$(du -sk -x "$MIRROR/target" 2>/dev/null | cut -f1)" && [ -n "$target_kb" ] && [ "$target_kb" -gt 20971520 ]; then
  target_gb="$(awk "BEGIN { printf \"%.1f\", $target_kb / 1048576 }")"
  printf 'warning: mirror target/ is %s GiB; run tools/mirror.sh --prune-target or tools/mirror.sh --clean to reclaim disk\n' "$target_gb" >&2
fi
if [ "$#" -eq 0 ]; then
  exec just check
fi
exec "$@"
