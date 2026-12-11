#!/usr/bin/env python3
"""Merge open fork PRs on an isolated branch, without compiling anything."""
from __future__ import annotations
import os
from pathlib import Path
import re
import subprocess
import sys

BRANCH = "integration/consolidated-prs-except-405"
SOURCES = [
    (450, "rebuild/4-shaders-modes-dx12"),  # cumulative: includes #447–#449
    (436, "integration/performance-stability-next"),
    (442, "fix/android-vulkan-optional"),
    (443, "feat/mobile-thermal-guard"),
    (455, "integration/solar-metar-font-fallback"),
    (456, "feat/mobile-camera-arrows"),
]
DECISIONS = []

def git(*args, check=True):
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    if r.stdout.strip(): print(r.stdout[-3500:], flush=True)
    if r.stderr.strip(): print(r.stderr[-3500:], file=sys.stderr, flush=True)
    if check and r.returncode: raise RuntimeError("git command failed: " + " ".join(args))
    return r

def conflicts():
    return git("diff", "--name-only", "--diff-filter=U").stdout.splitlines()

KEY = re.compile(r'^("(?:\\.|[^"\\])*"|[A-Za-z_][^:]*):')
MARKERS = re.compile(r"(?ms)^<<<<<<< [^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n")

def merge_locale(ours, theirs):
    original = ours.splitlines(keepends=True)
    existing = {m.group(1) for line in original if (m := KEY.match(line))}
    added = []
    for line in theirs.splitlines(keepends=True):
        if (m := KEY.match(line)) and m.group(1) not in existing:
            existing.add(m.group(1))
            added.append(line)
    return "".join(original + added)

def preference(number, path, ours, theirs):
    if number == 436:
        return "ours" if path in ("Cargo.toml", "Cargo.lock", "launcher/src-tauri/Cargo.lock") else "theirs"
    if number == 442: return "theirs"
    if number == 443:
        return "theirs" if "thermal" in (ours + theirs).lower() or "frame" in (ours + theirs).lower() else "ours"
    if number == 455:
        return "theirs" if any(x in path for x in ("font", "texttex", "solar", "weather", "game_lists", "map", "host", "metar")) else "ours"
    if number == 456:
        return "theirs" if any(x in path for x in ("camera", "mobile", "settings")) else "ours"
    return "ours"

def resolve(path, number):
    file = Path(path)
    if file.is_file():
        content = file.read_text(encoding="utf-8")
        hits = [0]
        def replace(m):
            hits[0] += 1
            ours, theirs = m.group(1), m.group(2)
            if "/locales/" in path and path.endswith(".yml"):
                choice, value = "locale-key-union", merge_locale(ours, theirs)
            else:
                choice = preference(number, path, ours, theirs)
                value = ours if choice == "ours" else theirs
            DECISIONS.append((number, path, choice, "hunk " + str(hits[0])))
            return value
        revised = MARKERS.sub(replace, content)
        if hits[0]:
            if "<<<<<<< " in revised or ">>>>>>> " in revised:
                raise RuntimeError("Unresolved marker: " + path)
            file.write_text(revised, encoding="utf-8")
            git("add", "--", path)
            return
    if git("show", ":2:" + path, check=False).returncode == 0:
        git("checkout", "--ours", "--", path)
        git("add", "--", path)
        DECISIONS.append((number, path, "ours-structural", "manual review"))
    else:
        git("rm", "-f", "--ignore-unmatch", "--", path)
        DECISIONS.append((number, path, "ours-deletion", "manual review"))

def check_features():
    tokens = {
        "436 cabin culling": "OMSI_CABIN_OCCLUSION",
        "436 ray-traced sun": "OMSI_RT_SUN_ONLY",
        "450 render batching": "OMSI_OPAQUE_DEPTH_SORT",
        "443 thermal guard": "thermal_guard",
        "455 font replacement": "set_font_fallback",
        "455 METAR": "Sync sunrise and sunset with METAR",
        "456 camera arrows": "Mobile camera arrows",
    }
    return [name for name, token in tokens.items()
            if git("grep", "-q", "-F", token, "--", ".", check=False).returncode]

def main():
    if os.environ.get("GITHUB_REF_NAME") != BRANCH:
        raise RuntimeError("Only the dedicated consolidation branch can run this job")
    git("config", "user.name", "openOMSI integration")
    git("config", "user.email", "integration@users.noreply.github.com")
    for number, name in SOURCES:
        git("fetch", "--no-tags", "origin",
            "refs/heads/" + name + ":refs/remotes/origin/pr-" + str(number))
        print("Merging PR #" + str(number) + ": " + name, flush=True)
        r = git("merge", "--no-ff", "--no-edit", "--no-commit",
                "refs/remotes/origin/pr-" + str(number), check=False)
        unresolved = conflicts()
        if r.returncode and not unresolved:
            raise RuntimeError("Merge failed without textual conflicts: PR #" + str(number))
        for path in unresolved:
            resolve(path, number)
        if conflicts():
            raise RuntimeError("Unresolved paths for PR #" + str(number))
        if Path(".git/MERGE_HEAD").exists():
            git("commit", "--no-edit")
        print("Recorded merge of #" + str(number), flush=True)
    missing = check_features()
    report = [
        "# Consolidated fork PRs (excluding #405)", "",
        "Sources: #436, #442, #443, #447, #448, #449, #450, #455, #456.",
        "#447–#449 are included transitively by #450.", "",
        "## Automatically resolved overlapping hunks", "",
        "| PR | Path | Resolution | Note |", "| --- | --- | --- | --- |"
    ]
    for number, path, side, note in DECISIONS:
        report.append("| #" + str(number) + " | " + path + " | " + side + " | " + note + " |")
    report += ["", "## Validation", "",
        "No compilation or test execution was performed by this Git-only workflow.",
        "Compilation, static checks, runtime checks and benchmarks await the user's approval.",
        "Textual conflict selections require review when compilation is authorized.",
        "PR #405 was not fetched or merged.", ""]
    if missing: report += ["Missing feature markers: " + ", ".join(missing)]
    else: report += ["All expected named feature markers were present."]
    Path("docs/CONSOLIDATED_PRS_REVIEW.md").write_text("\n".join(report) + "\n", encoding="utf-8")
    git("add", "docs/CONSOLIDATED_PRS_REVIEW.md")
    if git("diff", "--cached", "--quiet", check=False).returncode:
        git("commit", "-m", "docs: record conflict resolutions in consolidated PRs")
    git("rm", "-f", ".github/workflows/consolidate-prs-no-build.yml",
        "scripts/consolidate-prs-no-build.py")
    git("commit", "-m", "chore: remove temporary non-build consolidation workflow")
    if missing:
        print("Not pushing; missing feature markers: " + ", ".join(missing), file=sys.stderr)
        return 2
    if git("grep", "-n", "-I", "-E", r"^(<<<<<<< |=======|>>>>>>> )", "--",
           "crates", "launcher", "android", "apple", check=False).returncode == 0:
        print("Not pushing: conflict markers remain in code", file=sys.stderr)
        return 3
    # The Actions token has no workflows scope. Keep workflow files unchanged
    # in this single push; their integrated versions are applied afterwards
    # through the repository connector, without running any build.
    git("checkout", os.environ["GITHUB_SHA"], "--", ".github/workflows")
    git("reset", "--soft", os.environ["GITHUB_SHA"])
    git("add", "-A")
    git("commit", "-m", "Integrate open PRs except #405 (no compilation)")
    git("push", "origin", "HEAD:refs/heads/" + BRANCH)
    print("Integrated source branch pushed without compiling.", flush=True)
    return 0

if __name__ == "__main__":
    sys.exit(main())
