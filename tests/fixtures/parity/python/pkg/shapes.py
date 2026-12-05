"""Shapes used by the parity fixture.

This docstring spans several lines and must not count as source.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable
    from collections.abc import Sequence
    from pathlib import Path


LIMIT = 10; OFFSET = 2  # two statements on one line
TABLE = {
    "circle": 1,
    "square": 2,
}
BANNER = """
plain multi-line string assigned to a name
"""
LONG = "first" \
    "second"


@dataclass(frozen=True)
class Circle:
    """A circle."""

    radius: float

    def area(self) -> float:
        """Return the area."""
        return math.pi * self.radius**2

    @property
    def diameter(self) -> float:
        return self.radius * 2

    def describe(self, verbose: bool = False) -> str:
        # leading comment inside the body
        label = f"circle r={self.radius}"
        if verbose and self.radius > LIMIT:
            label = f"""big {
                self.radius
            } circle"""
        return label


class Square:
    side: float = 1.0

    def area(self) -> float:
        return self.side**2

    class Meta:
        def name(self) -> str:
            return "square"


def classify(value: float, kinds: Sequence[str] | None = None) -> str:
    """Classify a value with many branches."""
    if value < 0:
        return "negative"
    elif value == 0:
        return "zero"
    elif value < 1:
        return "fraction"
    result = "other"
    for kind in kinds or []:
        if kind == "small" and value < 10:
            result = kind
            break
        if kind == "large" or value > 1000:
            result = kind
            continue
    while value > 100 and result != "huge":
        value /= 10
        result = "huge" if value < 100 else result
    try:
        assert value >= 0, "must be positive"
    except AssertionError:
        result = "invalid"
    evens = [item for item in range(int(value)) if item % 2 == 0]
    return result if evens else "empty"


def total_area(shapes: Iterable[Circle]) -> float:
    def one(shape: Circle) -> float:
        if shape.radius < 0:
            return 0.0
        return shape.area()

    total = 0.0
    for shape in shapes:
        total += one(shape)
    return total


def total_perimeter(items: Iterable[Circle]) -> float:
    def single(item: Circle) -> float:
        if item.radius < 0:
            return 0.0
        return item.area()

    acc = 0.0
    for item in items:
        acc += single(item)
    return acc


if LIMIT > 5:
    def hidden_by_condition() -> int:
        if OFFSET:
            return 1
        return 2


try:
    import json
except ImportError:
    def fallback() -> None:
        return None
