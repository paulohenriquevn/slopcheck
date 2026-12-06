/**
 * Fixture for the parity corpus.
 * Block comments must not count as source.
 */
import { readFile } from "node:fs/promises";

const LIMIT = 10; // trailing comment
const NAMES = [
  "alpha",
  "beta",
];

export function classify(value, kinds) {
  if (value < 0) {
    return "negative";
  } else if (value === 0) {
    return "zero";
  }
  let result = "other";
  for (const kind of kinds ?? []) {
    if (kind === "small" && value < LIMIT) {
      result = kind;
      break;
    }
    if (kind === "large" || value > 1000) {
      result = kind;
      continue;
    }
  }
  for (let index = 0; index < 3; index += 1) {
    result = index % 2 === 0 ? result : `${result}!`;
  }
  while (value > 100 && result !== "huge") {
    value /= 10;
  }
  do {
    value += 1;
  } while (value < 3);
  switch (result) {
    case "small":
      return 1;
    case "large":
      return 2;
    default:
      break;
  }
  try {
    JSON.parse(result);
  } catch (error) {
    result = "invalid";
  }
  return result;
}

const double = (value) => value * 2;

const triple = function (value) {
  return value * 3;
};

const curried = () => () => 1;

const totals = NAMES.map((name) => {
  if (name.length > 4) {
    return name.length;
  }
  return 0;
});

NAMES.forEach((name) => {
  if (name) {
    console.log(name);
  }
});

function* counter(limit) {
  for (let index = 0; index < limit; index += 1) {
    yield index;
  }
}

export class Shape {
  constructor(name) {
    this.name = name;
  }

  describe(verbose) {
    const label = `shape ${this.name}`;
    if (verbose && this.name) {
      return `${label} (verbose)`;
    }
    return label;
  }

  static create(name) {
    return new Shape(name);
  }

  get upper() {
    return this.name.toUpperCase();
  }
}

export async function load(path) {
  const text = await readFile(path, "utf8");
  if (!text) {
    return [];
  }
  const rows = [];
  for (const line of text.split("\n")) {
    if (!line) {
      continue;
    }
    rows.push(line.trim());
  }
  return rows;
}

export async function loadOther(file) {
  const body = await readFile(file, "utf8");
  if (!body) {
    return [];
  }
  const out = [];
  for (const entry of body.split("\n")) {
    if (!entry) {
      continue;
    }
    out.push(entry.trim());
  }
  return out;
}

export { double, triple, curried, totals, counter };
