#!/usr/bin/env python3
"""Run the checked examples and assert their committed output.

Each `examples/<name>/.expect.toml` lists the commands that make the example
truthful. A case names the arguments, the exit code, and the committed snapshot
under `.expected/`. The runner prints a unified diff and fails when a command's
stdout no longer matches, so a drift in linecop or in the example fails
`just check` instead of silently changing the site.

The manifest and its snapshots are dot-prefixed, so linecop ignores them and a
scan sees only the files the example is about.

A case with `capture` also writes the output the site reads: the coloured bytes
to `capture`, and, for a coloured run, the stripped bytes beside it under a
`.txt` name. The site quotes those files, so the page cannot show a command
that did not run.

Run with `--update` after an intentional change. This script is the only entry
point; `www/generate.sh` calls it and `just docs::examples` wraps it.
"""

from __future__ import annotations

import argparse
import difflib
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXAMPLES = ROOT / "examples"
ANSI = re.compile(r"\x1b\[[0-9;]*[A-Za-z]")
DOT = re.compile(r"(?<![\w.])\./")


def strip_ansi(text: str) -> str:
    return ANSI.sub("", text)


def normalize(text: str) -> str:
    """Drop the `./` a scan of `.` puts on every path."""
    return DOT.sub("", text)


def environment(color: bool) -> dict[str, str]:
    env = {
        "PATH": os.environ.get("PATH", ""),
        "TZ": "UTC",
        "SOURCE_DATE_EPOCH": "1704067200",
        "COLUMNS": "100",
        "LANG": "C.UTF-8",
        "LC_ALL": "C.UTF-8",
    }
    if not color:
        env["NO_COLOR"] = "1"
    return env


def run_case(binary: Path, example: Path, case: dict) -> tuple[str, str, int]:
    args = list(case.get("args", ()))
    color = bool(case.get("color", False))
    invocation = [str(binary)]
    if color:
        invocation += ["--color", "always"]
    invocation += args
    completed = subprocess.run(
        invocation,
        cwd=example,
        env=environment(color),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if completed.stderr:
        sys.stderr.write(completed.stderr)
    return completed.stdout, completed.stderr, completed.returncode


def plain_output(output: str, color: bool) -> str:
    return normalize(strip_ansi(output) if color else output)


def capture_output(output: str, color: bool) -> str:
    # The ANSI codes sit between `m` and `./`, so the plain regex cannot see the
    # path. A capture has no other `./`, and every path in these examples is
    # project-relative.
    if color:
        return output.replace("./", "")
    return output


def compare(expected_file: Path, actual: str) -> list[str]:
    expected = expected_file.read_text(encoding="utf-8")
    if expected == actual:
        return []
    return list(
        difflib.unified_diff(
            expected.splitlines(keepends=True),
            actual.splitlines(keepends=True),
            fromfile=str(expected_file.relative_to(ROOT)),
            tofile="actual",
        )
    )


def write_text(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--binary",
        type=Path,
        default=ROOT / "target/debug/linecop",
        help="linecop binary under test (default: target/debug/linecop)",
    )
    parser.add_argument(
        "--update",
        action="store_true",
        help="rewrite each expected snapshot from this run",
    )
    parser.add_argument(
        "--emit",
        type=Path,
        help="write every case's capture files under this directory",
    )
    args = parser.parse_args()

    binary = args.binary.resolve()
    if not binary.is_file():
        print(f"check-examples: {binary} is missing; run: cargo build", file=sys.stderr)
        return 1
    if args.emit is not None:
        args.emit.mkdir(parents=True, exist_ok=True)

    manifests = sorted(EXAMPLES.glob("*/.expect.toml"))
    if not manifests:
        print("check-examples: no examples/*/.expect.toml found", file=sys.stderr)
        return 1

    failed = False
    for manifest in manifests:
        example = manifest.parent
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        cases = data.get("case", [])
        if not cases:
            print(f"{example.name}: .expect.toml has no [[case]]", file=sys.stderr)
            failed = True
            continue

        for number, case in enumerate(cases, start=1):
            output, _, code = run_case(binary, example, case)
            color = bool(case.get("color", False))
            plain = plain_output(output, color)
            wanted = int(case.get("exit", 0))
            snapshot = example / ".expected" / case["expect"]

            if args.update:
                write_text(snapshot, plain)

            if code != wanted:
                print(
                    f"{example.name}: case {number} ({' '.join(case.get('args', []))}) "
                    f"exited {code}, expected {wanted}",
                    file=sys.stderr,
                )
                failed = True
                continue

            if not snapshot.is_file():
                print(
                    f"{example.name}: {snapshot.relative_to(ROOT)} is missing; "
                    "run: just docs::examples-update",
                    file=sys.stderr,
                )
                failed = True
                continue

            diff = compare(snapshot, plain)
            if diff:
                print(
                    f"{example.name}: case {number} does not match "
                    f"{snapshot.relative_to(ROOT)}",
                    file=sys.stderr,
                )
                sys.stderr.writelines(diff)
                failed = True
                continue

            capture = case.get("capture")
            if capture and args.emit is not None:
                write_text(args.emit / capture, capture_output(output, color))
                if color:
                    write_text(args.emit / Path(capture).with_suffix(".txt"), plain)

        print(f"examples/{example.name}: {len(cases)} cases passed")

    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
