#!/usr/bin/env python3
"""Build the tables and the erosion chart of the pilot from the harness output.

Reads `raw/<arm>_rep<n>/checkpoint_results.jsonl`, the file the slop-code-bench harness writes
for each run, and prints Markdown tables to stdout. With `--svg PATH` it also writes the erosion
curves as an SVG file. Nothing here recomputes a score: every value is copied from the harness
rows or is an arithmetic mean, difference or range of them.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

ARMS = ("control", "treatment")
REPETITIONS = (1, 2)
PROBLEMS = ("code_search", "mvvault", "metric_transform_lang")
QUALITY_METRICS = ("verbosity", "erosion")
PASS_METRICS = ("strict_pass_rate", "core_pass_rate", "isolated_pass_rate")
COST_METRICS = ("cost", "duration", "steps")
TOKEN_METRICS = ("input", "output", "cache_read", "cache_write")

Row = dict
Runs = dict[tuple[str, int], list[Row]]


def load_runs(raw_dir: Path) -> Runs:
    runs: Runs = {}
    for arm in ARMS:
        for repetition in REPETITIONS:
            path = raw_dir / f"{arm}_rep{repetition}" / "checkpoint_results.jsonl"
            if not path.is_file():
                raise FileNotFoundError(f"missing harness output: {path}")
            with path.open(encoding="utf-8") as handle:
                runs[(arm, repetition)] = [json.loads(line) for line in handle if line.strip()]
    return runs


def checkpoint_number(row: Row) -> int:
    return int(row["checkpoint"].rsplit("_", 1)[1])


def rows_of(runs: Runs, arm: str, repetition: int, problem: str) -> list[Row]:
    selected = [row for row in runs[(arm, repetition)] if row["problem"] == problem]
    return sorted(selected, key=checkpoint_number)


def mean(values: list[float]) -> float | None:
    return sum(values) / len(values) if values else None


def measured(rows: list[Row], metric: str) -> list[float]:
    return [row[metric] for row in rows if row.get(metric) is not None]


def fmt(value: float | None, digits: int = 3) -> str:
    return "n/a" if value is None else f"{value:.{digits}f}"


def signed(value: float | None, digits: int = 3) -> str:
    return "n/a" if value is None else f"{value:+.{digits}f}"


def table(header: list[str], body: list[list[str]]) -> str:
    lines = ["| " + " | ".join(header) + " |", "|" + "|".join("---" for _ in header) + "|"]
    lines.extend("| " + " | ".join(line) + " |" for line in body)
    return "\n".join(lines)


def per_checkpoint_table(runs: Runs) -> str:
    header = [
        "Problem", "Checkpoint", "Arm", "Rep", "Verbosity", "Erosion", "Strict", "Core",
        "Isolated", "Cost (USD)", "Time (s)", "Steps", "Input", "Output", "Cache read",
        "Cache write",
    ]
    body = []
    for problem in PROBLEMS:
        for arm in ARMS:
            for repetition in REPETITIONS:
                for row in rows_of(runs, arm, repetition, problem):
                    state = "" if row.get("state") == "ran" else f" ({row.get('state')})"
                    body.append([
                        problem, f"{checkpoint_number(row)}{state}", arm, str(repetition),
                        fmt(row.get("verbosity")), fmt(row.get("erosion")),
                        fmt(row.get("strict_pass_rate")), fmt(row.get("core_pass_rate")),
                        fmt(row.get("isolated_pass_rate")), fmt(row.get("cost"), 2),
                        fmt(row.get("duration"), 0), str(row.get("steps")),
                        *(str(row.get(metric)) for metric in TOKEN_METRICS),
                    ])
    return table(header, body)


def run_mean(runs: Runs, arm: str, repetition: int, problem: str, metric: str) -> float | None:
    return mean(measured(rows_of(runs, arm, repetition, problem), metric))


def comparison_table(runs: Runs, metrics: tuple[str, ...]) -> str:
    """Per problem: mean over checkpoints in each run, arm difference and repetition spread."""
    header = [
        "Metric", "Problem", "Control rep 1", "Control rep 2", "Treatment rep 1",
        "Treatment rep 2", "Difference (T - C)", "Spread control", "Spread treatment",
        "Ranges overlap",
    ]
    body = []
    for metric in metrics:
        for problem in PROBLEMS:
            control = [run_mean(runs, "control", rep, problem, metric) for rep in REPETITIONS]
            treatment = [run_mean(runs, "treatment", rep, problem, metric) for rep in REPETITIONS]
            if None in control or None in treatment:
                body.append([metric, problem, *map(fmt, control + treatment), "n/a", "n/a", "n/a", "n/a"])
                continue
            difference = mean(treatment) - mean(control)
            overlap = max(min(control), min(treatment)) <= min(max(control), max(treatment))
            body.append([
                metric, problem, *map(fmt, control + treatment), signed(difference),
                fmt(max(control) - min(control)), fmt(max(treatment) - min(treatment)),
                "yes" if overlap else "no",
            ])
    return table(header, body)


def erosion_curve_table(runs: Runs) -> str:
    header = ["Problem", "Checkpoint", "Control rep 1", "Control rep 2", "Treatment rep 1", "Treatment rep 2"]
    body = []
    for problem in PROBLEMS:
        series = {
            (arm, rep): {checkpoint_number(row): row.get("erosion") for row in rows_of(runs, arm, rep, problem)}
            for arm in ARMS for rep in REPETITIONS
        }
        checkpoints = sorted({number for values in series.values() for number in values})
        for number in checkpoints:
            body.append([
                problem, str(number),
                *(fmt(series[(arm, rep)].get(number)) for arm in ARMS for rep in REPETITIONS),
            ])
    return table(header, body)


def totals_table(runs: Runs) -> str:
    header = [
        "Run", "Checkpoints", "Agent errors", "Judge failures", "Cost (USD)", "Time (s)", "Steps",
        "Input", "Output", "Cache read", "Cache write",
    ]
    body = []
    for arm in ARMS:
        for repetition in REPETITIONS:
            rows = runs[(arm, repetition)]
            body.append([
                f"{arm}_rep{repetition}", str(len(rows)),
                str(sum(1 for row in rows if row.get("state") != "ran")),
                str(sum(1 for row in rows if row.get("erosion") is None)),
                fmt(sum(measured(rows, "cost")), 2), fmt(sum(measured(rows, "duration")), 0),
                str(sum(measured(rows, "steps"))),
                *(str(sum(measured(rows, metric))) for metric in TOKEN_METRICS),
            ])
    all_rows = [row for rows in runs.values() for row in rows]
    body.append([
        "all", str(len(all_rows)), str(sum(1 for row in all_rows if row.get("state") != "ran")),
        str(sum(1 for row in all_rows if row.get("erosion") is None)),
        fmt(sum(measured(all_rows, "cost")), 2), fmt(sum(measured(all_rows, "duration")), 0),
        str(sum(measured(all_rows, "steps"))),
        *(str(sum(measured(all_rows, metric))) for metric in TOKEN_METRICS),
    ])
    return table(header, body)


def write_erosion_svg(runs: Runs, path: Path) -> None:
    panel_width, panel_height, margin_left, margin_top, gap = 250, 180, 50, 50, 40
    width = margin_left + len(PROBLEMS) * (panel_width + gap)
    height = margin_top + panel_height + 70
    styles = {
        ("control", 1): ("#b4451f", ""), ("control", 2): ("#b4451f", "5 4"),
        ("treatment", 1): ("#1f6fb4", ""), ("treatment", 2): ("#1f6fb4", "5 4"),
    }
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" '
        f'font-family="sans-serif" font-size="11">',
        f'<rect width="{width}" height="{height}" fill="#ffffff"/>',
        '<text x="50" y="20" font-size="13" font-weight="bold">Erosion by checkpoint '
        "(scb-check 0.1.3), four runs per problem</text>",
    ]
    for index, problem in enumerate(PROBLEMS):
        left = margin_left + index * (panel_width + gap)
        count = max(checkpoint_number(row) for row in rows_of(runs, "control", 1, problem))

        def x_of(number: int, left: int = left, count: int = count) -> float:
            return left + (number - 1) * panel_width / (count - 1)

        def y_of(value: float) -> float:
            return margin_top + panel_height * (1 - value)

        parts.append(f'<text x="{left}" y="{margin_top - 8}" font-weight="bold">{problem}</text>')
        for tick in (0, 0.25, 0.5, 0.75, 1):
            parts.append(
                f'<line x1="{left}" y1="{y_of(tick)}" x2="{left + panel_width}" y2="{y_of(tick)}" '
                f'stroke="#dddddd"/><text x="{left - 6}" y="{y_of(tick) + 4}" text-anchor="end">{tick}</text>'
            )
        for number in range(1, count + 1):
            parts.append(
                f'<text x="{x_of(number)}" y="{margin_top + panel_height + 15}" text-anchor="middle">{number}</text>'
            )
        for (arm, repetition), (color, dash) in styles.items():
            points = [
                (checkpoint_number(row), row["erosion"])
                for row in rows_of(runs, arm, repetition, problem)
                if row.get("erosion") is not None
            ]
            coordinates = " ".join(f"{x_of(number):.1f},{y_of(value):.1f}" for number, value in points)
            dash_attribute = f' stroke-dasharray="{dash}"' if dash else ""
            parts.append(
                f'<polyline points="{coordinates}" fill="none" stroke="{color}" stroke-width="2"{dash_attribute}/>'
            )
            parts.extend(
                f'<circle cx="{x_of(number):.1f}" cy="{y_of(value):.1f}" r="2.5" fill="{color}"/>'
                for number, value in points
            )
    legend_y = margin_top + panel_height + 45
    for offset, ((arm, repetition), (color, dash)) in enumerate(styles.items()):
        x = margin_left + offset * 170
        dash_attribute = f' stroke-dasharray="{dash}"' if dash else ""
        parts.append(
            f'<line x1="{x}" y1="{legend_y}" x2="{x + 30}" y2="{legend_y}" stroke="{color}" '
            f'stroke-width="2"{dash_attribute}/><text x="{x + 36}" y="{legend_y + 4}">{arm}, rep {repetition}</text>'
        )
    parts.append("</svg>")
    path.write_text("\n".join(parts) + "\n", encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--raw", type=Path, default=Path(__file__).parent / "raw")
    parser.add_argument("--svg", type=Path, help="write the erosion curves to this SVG file")
    arguments = parser.parse_args()

    runs = load_runs(arguments.raw)
    sections = [
        ("Totals per run", totals_table(runs)),
        ("Quality, per problem (mean over the checkpoints the judge measured)", comparison_table(runs, QUALITY_METRICS)),
        ("Tests, per problem (mean over checkpoints)", comparison_table(runs, PASS_METRICS)),
        ("Cost, time and steps, per problem (mean per checkpoint)", comparison_table(runs, COST_METRICS)),
        ("Erosion by checkpoint", erosion_curve_table(runs)),
        ("Every checkpoint", per_checkpoint_table(runs)),
    ]
    for title, content in sections:
        print(f"## {title}\n\n{content}\n")
    if arguments.svg:
        write_erosion_svg(runs, arguments.svg)
    return 0


if __name__ == "__main__":
    sys.exit(main())
