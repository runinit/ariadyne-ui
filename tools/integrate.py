#!/usr/bin/env python3
"""Batch cherry-pick helper for parallel component ports.

Usage:
    python3 tools/integrate.py <sha>...

For each commit SHA, runs `git cherry-pick <sha>`. If a conflict hits only
generated files (`crates/ariadyne-ui/assets/ariadyne*.css`,
`docs/inventory.json`, `docs/INVENTORY.md`), regenerates them via `tools/css.py`
and `tools/inventory.py`, validates `tools/parity/states.mjs` when present,
stages them, and finishes the pick.
Any non-generated conflict stops immediately with exit code 1 so source code
conflicts are always resolved deliberately.
"""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOLS_DIR = Path(__file__).resolve().parent
if str(TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(TOOLS_DIR))

import css as css_tool  # noqa: E402
import inventory as inventory_tool  # noqa: E402

GENERATED = {
    path.relative_to(ROOT).as_posix()
    for path in (
        css_tool.BUNDLE,
        *(css_tool.ASSETS / f"ariadyne-{tier}.css" for tier in css_tool.TIER_STEMS),
        inventory_tool.JSON,
        inventory_tool.MD,
    )
}


def run(cmd: list[str], *, check: bool = True, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=ROOT, text=True, capture_output=True, check=check, env=env)


def unmerged_files() -> list[str]:
    res = run(["git", "diff", "--name-only", "--diff-filter=U"])
    return [line.strip() for line in res.stdout.splitlines() if line.strip()]


def integrate_one(sha: str) -> int:
    print(f"=== cherry-pick {sha} ===")
    res = run(["git", "cherry-pick", sha], check=False)
    if res.returncode == 0:
        print(res.stdout.strip() or f"applied {sha}")
        return 0

    conflicts = unmerged_files()
    if not conflicts:
        sys.stderr.write(res.stdout + res.stderr)
        return res.returncode

    non_generated = [path for path in conflicts if path not in GENERATED]
    if non_generated:
        sys.stderr.write(f"Non-generated conflict(s) on {sha}:\n")
        for path in conflicts:
            tag = "generated" if path in GENERATED else "SOURCE"
            sys.stderr.write(f"  [{tag}] {path}\n")
        sys.stderr.write("Resolve source conflict(s), regenerate if needed, and run `git cherry-pick --continue`.\n")
        return 1

    print(f"Regenerating generated-only conflict(s): {', '.join(conflicts)}")
    for script in (["python3", "tools/css.py"], ["python3", "tools/css.py", "--check"], ["python3", "tools/inventory.py"], ["python3", "tools/inventory.py", "--check"]):
        step = run(script, check=False)
        if step.returncode != 0:
            sys.stderr.write(step.stdout + step.stderr)
            return step.returncode

    states = ROOT / "tools/parity/states.mjs"
    if states.exists():
        check_js = run(["node", "--check", "tools/parity/states.mjs"], check=False)
        if check_js.returncode != 0:
            sys.stderr.write(check_js.stdout + check_js.stderr)
            return check_js.returncode

    stage_paths = sorted(set(conflicts) | GENERATED)
    add = run(["git", "add", *stage_paths], check=False)
    if add.returncode != 0:
        sys.stderr.write(add.stdout + add.stderr)
        return add.returncode

    cont = run(
        ["git", "-c", "core.editor=true", "cherry-pick", "--continue"],
        check=False,
        env={**os.environ, "GIT_EDITOR": "true"},
    )
    if cont.returncode != 0:
        sys.stderr.write(cont.stdout + cont.stderr)
        return cont.returncode

    print(cont.stdout.strip() or f"resolved and applied {sha}")
    return 0


def main(argv: list[str]) -> int:
    if not argv:
        sys.stderr.write("usage: python3 tools/integrate.py <sha>...\n")
        return 2
    for sha in argv:
        rc = integrate_one(sha)
        if rc != 0:
            return rc
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
