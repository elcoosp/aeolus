#!/usr/bin/env python3
"""The CI perf gate's comparison (the §4 contract's committed baseline).

Parses the divan output of `cargo bench -p aeolus-gpui --bench
perf_contract`, extracts the pinned arms' median nanoseconds, and
fails (exit 1) when the static walk regresses more than 5% or the
cell-warm path exceeds 2x its baseline — the additive gate, never
touching the other CI jobs.

Usage: python3 tools/compare_baselines.py <divan-output-file>
"""
import json
import re
import sys
from pathlib import Path

BASELINES = Path(__file__).parent.parent / "crates/aeolus-gpui/benches/baselines.json"


TIME_RE = re.compile(r"([\d.]+)\s*(ns|µs|μs|ms|s)\b")
FACTORS = {"ns": 1.0, "µs": 1e3, "μs": 1e3, "ms": 1e6, "s": 1e9}


def _to_ns(fragment):
    m = TIME_RE.search(fragment)
    if not m:
        return None
    return float(m.group(1)) * FACTORS[m.group(2)]


def parse_divan(text):
    """Extract (bench, median-ns) pairs from divan's default output.

    Divan's tree output looks like::

        perf_contract      fastest  │ slowest  │ median   │ mean     │ samples │ iters
        ├─ cell_warm       1.452 µs │ 6.25 µs  │ 1.521 µs │ 1.844 µs │ 100     │ 100
        ╰─ v0x_static_lane 39.69 ns │ 15.47 µs │ 48.69 ns │ 200.3 ns │ 100     │ 100

    The bench name rides the first column behind a tree glyph
    (`├─`/`╰─`) and the measurement is the *median* column (the third
    `│`-separated field), not the first (fastest) value on the line.
    Lines without the tree/column shape fall back to the plain
    `name <value><unit>` form.
    """
    out = {}
    for line in text.splitlines():
        stripped = line.strip().lstrip("├╰─ ").strip()
        if "│" in stripped:
            columns = stripped.split("│")
            head = columns[0].strip().split()
            if len(head) < 2 or len(columns) < 3:
                continue
            median = _to_ns(columns[2])
            if median is not None:
                out[head[0]] = median
            continue
        m = re.match(r"([\w/]+)\s+([\d.]+)\s*(ns|µs|μs|ms|s)\b", stripped)
        if m:
            out[m.group(1)] = float(m.group(2)) * FACTORS[m.group(3)]
    return out


def main() -> int:
    raw = Path(sys.argv[1]).read_text() if len(sys.argv) > 1 else sys.stdin.read()
    measured = parse_divan(raw)
    baselines = json.loads(BASELINES.read_text())
    failures = []
    for arm in ("static_walk_button", "hand_button_chain", "static_clone_button", "cell_warm", "cell_cold"):
        base = baselines[arm]
        got = measured.get(arm)
        if got is None:
            failures.append(f"{arm}: no measurement found in the bench output")
            continue
        ratio = got / base
        line = f"{arm}: {got:.0f}ns vs baseline {base}ns (x{ratio:.2f})"
        print(line)
        if arm == "static_walk_button" and ratio > 1.05:
            failures.append(line + " — the walk regression exceeds the 5% gate")
        if arm == "cell_warm" and ratio > 2.0:
            failures.append(line + " — the cell-warm path exceeds 2x the baseline")
    if failures:
        print("PERF GATE FAILED:")
        print("\n".join(failures))
        return 1
    print("perf gate passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
