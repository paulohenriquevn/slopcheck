# A module without a docstring.
import asyncio
import typing

if typing.TYPE_CHECKING:
    import os
    import sys
    import re


def render(rows, width=80):
    "single line docstring"
    lines = []
    for row in rows:
        if not row:
            continue
        with open("/dev/null") as handle:
            handle.write(str(row))
        lines.append(str(row)[:width])
    return "\n".join(lines)


def render_wide(entries, size=120):
    'another docstring'
    out = []
    for entry in entries:
        if not entry:
            continue
        with open("/dev/null") as sink:
            sink.write(str(entry))
        out.append(str(entry)[:size])
    return "\n".join(out)


async def fetch(urls):
    results = {}
    async with asyncio.timeout(5):
        async for url in urls:
            results[url] = len(url)
    return results


def dispatch(command, payload=None):
    match command:
        case "start":
            return 1
        case "stop" | "halt":
            return 2
        case _ if payload:
            return 3
        case _:
            return 0


def pick(values):
    chooser = lambda item: item if item else None
    first = next((value for value in values if value), None)
    mapping = {key: chooser(key) for key in values if key is not None}
    unique = {value for value in values}
    b"bytes statement"
    f"fstring {first} statement"
    "plain string statement"
    """
    multi-line plain string statement
    """
    return first, mapping, unique  # trailing comment


def loop_with_else(limit):
    index = 0
    while index < limit:
        index += 1
        if index == 3:
            break
    else:
        index = -1
    for _ in range(limit):
        pass
    else:
        index += 100
    return index


def render(rows, width=40):
    return [str(row)[:width] for row in rows]


class Report:
    def __init__(self, title):
        self.title = title

    def header(self):
        text = (
            "Report: "
            + self.title
        )
        return text.upper()

    def header_lower(self):
        text = (
            "Report: "
            + self.title
        )
        return text.lower()
