#!/bin/sh
# Print the CSS behind one upstream component's Tailwind classes: tools/tw.sh button
set -eu
cd "$(dirname "$0")"
src=../upstream/registry/cojeev
[ -f "$src/ui/$1.tsx" ] || { echo "no upstream component '$1'" >&2; exit 1; }
[ -d node_modules ] || npm ci --ignore-scripts --no-audit --no-fund >&2
npx @tailwindcss/cli -i - <<EOF 2>/dev/null | sed -n '/^@layer utilities {/,/^}/p'
@layer theme, utilities;
@import "tailwindcss/theme.css" layer(theme);
@import "tailwindcss/utilities.css" layer(utilities) source(none);
@import "$src/styles/theme.css";
@source "$src/ui/$1.tsx";
EOF
