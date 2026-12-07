# slopcheck

![slopcheck: how much AI slop is in your code?](assets/banner.png)

slopcheck measures AI slop in source code without running it. It reports the two scores that
[SlopCodeBench](https://www.scbench.ai/) uses, verbosity and erosion, for Python, JavaScript,
TypeScript, Go and Rust, and lists the duplicated blocks, rule matches and complex functions behind
each score.

The counting follows [scb-check](https://github.com/gabeorlanski/scb-check), the tool by Gabriel
Orlanski that the SlopCodeBench pipeline runs to compute both scores. slopcheck is a single Rust
binary that brings that model to Go and adds a rule catalog for each language it supports.

## How close the numbers are to scb-check

I ran both tools on nine source trees on 2026-12-05, against scb-check 0.2.0, with
`scripts/compare-with-oracle.sh`.

| Tree | Language | Files | Source lines | Counts and erosion |
|---|---|---:|---:|---|
| scb-check 0.2.0, `src` | Python | 38 | 5,095 | equal |
| slop-code-bench at `de70a47`, `src` | Python | 206 | 40,267 | equal |
| ast-grep-core 0.51.3, `src` | Rust | 21 | 4,451 | equal |
| ignore 0.4.35 | Rust | 13 | 6,035 | equal |
| five private codebases | TypeScript | 770 | 66,154 | equal |

"Equal" covers files scanned, syntax nodes, source lines, clone lines, function count, the number
of functions above each complexity threshold, the four mass totals and both erosion scores. The
integer counts match exactly and the floating-point values agree to within 1e-6.

The first run on slop-code-bench was off by 2 source lines out of 40,267. An f-string with escaped
braces was the cause, and it is now a regression test.

What this comparison leaves out:

- Verbosity is compared only through its clone lines. Rule matches are a separate catalog in each
  tool, so a verbosity score from slopcheck is higher or lower than one from scb-check whenever
  rules fire.
- SlopCodeBench at `de70a47` pins scb-check 0.1.3, which decides differently which Python
  definitions count as functions. On the slop-code-bench tree both versions report an erosion of
  0.508751. On the parity fixture in this repository, 0.1.3 counts 24 functions where 0.2.0 and
  slopcheck count 21.
- JavaScript was compared only on the fixture in this repository. The real trees are Python, Rust
  and TypeScript, and their `.tsx` files were left out because scb-check does not read them.
- Go and TSX are outside what scb-check supports. The expected values in `tests/go.rs` were worked
  out by hand.

## What it changes when an agent uses it

I ran a pilot on SlopCodeBench on 2026-12-06: the same agent (Claude Code 2.1.337, `opus-5`) solved
three problems, 16 checkpoints, with and without one extra paragraph in the prompt telling it to run
`slopcheck check` and fix the findings before finishing each checkpoint. Each arm ran twice, 64
sessions in total. The benchmark's harness ran the sessions and scb-check 0.1.3 scored them;
slopcheck was not the judge.

| Measure | Without slopcheck (rep 1, rep 2) | With slopcheck (rep 1, rep 2) |
|---|---|---|
| Erosion, per checkpoint | 0.076 to 0.851 over 30 checkpoints | 0.000 in all 32 checkpoints |
| Verbosity, mean per run | 0.331, 0.220 | 0.107, 0.133 |
| Tests passed, of 1,473 | 1,386, 1,372 | 1,359, 1,370 |
| Cost at the CLI's price table | US$ 95.68, US$ 126.00 | US$ 134.11, US$ 115.53 |

Erosion fell by more than the spread between repetitions in the three problems, and verbosity in two
of them. No problem shows a difference in pass rate clearly larger than that spread.

What the pilot does not show:

- The agent optimized the metric the judge measures. It reached zero erosion by leaving no function
  above cyclomatic complexity 10, the threshold both tools count. Nobody read the code, so the pilot
  says nothing about whether it is easier to maintain.
- The agent with slopcheck passed fewer tests in both repetitions, 14.5 of 1,473 on average. That is
  the size of the spread between the two runs without it (14 tests), and four runs can't tell a
  drop of 1 percentage point from noise.
- Three problems of 36, picked by hand, two repetitions per arm, no significance test.
- scb-check crashed on two checkpoints of one run without slopcheck, so those two have no score.

The design written before the runs, the full report and the result files are in
[`evals/scbench-pilot`](evals/scbench-pilot/REPORT.md).

## Install

```bash
cargo install --git https://github.com/paulohenriquevn/slopcheck
```

Or, from a clone:

```bash
cargo install --path .
```

## Usage

```bash
slopcheck check src/                      # scores and findings, as text
slopcheck check src/ --format json        # the full report
slopcheck check src/ --format sarif       # for code-scanning tools
slopcheck check src/ --max-erosion 0.4    # exit 1 above this erosion
slopcheck check src/ --max-verbosity 0.2  # exit 1 above this verbosity
slopcheck check src/ --no-rules           # clones only, as in the comparison above
slopcheck check src/ --include-info       # also run the `info` rules
slopcheck check src/ --exclude 'gen/**'   # leave paths out (repeatable)
slopcheck rules --language go             # list the rule catalog
```

Text output for the Rust parity fixture:

```text
verbosity  0.159   14 of 88 source lines flagged (14 by clones, 0 by rules)
erosion    0.589   1 of 10 functions have cyclomatic complexity above 10
cognitive  0.731   1 of 10 functions have cognitive complexity above 10
scanned    1 files: rust 1 files / 88 lines

complex functions (1):
  tests/fixtures/parity/rust/lib.rs:59 classify  cyclomatic 14, cognitive 21, 26 lines

duplicated blocks (2 groups):
  tests/fixtures/parity/rust/lib.rs:109-118  tests/fixtures/parity/rust/lib.rs:120-129
      pub fn names(registry: &Registry) -> Vec<String> {
  tests/fixtures/parity/rust/lib.rs:111-116  tests/fixtures/parity/rust/lib.rs:122-127
      for name in registry.shapes.keys() {
```

Exit codes: `0` when the analysis ran, `1` when a score is above a limit given with `--max-erosion`
or `--max-verbosity`, and `2` when the analysis could not run (missing path, no source files,
invalid option).

Directories are walked with `.gitignore` respected. `node_modules`, `target`, `vendor`, `dist`,
`build`, virtual environments and tool caches are always left out.

## The scores

All three are fractions between 0 and 1, and lower is better.

Verbosity is the share of source lines flagged by a duplicated block or by a rule. A line flagged
by both counts once.

Erosion is the share of complexity mass held by functions whose cyclomatic complexity is above 10.
The mass of a function is `complexity * sqrt(source lines)`. A score of 0 means no function is above
the threshold, and 1 means all the mass sits in functions that are.

Cognitive erosion is the same share, computed with cognitive complexity.

A duplicated block is a function or a compound statement (an `if`, a loop, a `try`, a `match`)
with at least 3 source lines whose syntax tree equals another one after identifiers are replaced by
placeholders and literals by their category.
Two functions that differ only in names and constants are duplicates.

## Rule catalog

Rules are [ast-grep](https://ast-grep.github.io/) YAML files in `rules/`, compiled into the binary.
`warning` rules count toward verbosity. `info` rules run only with `--include-info`.

| Rule | Languages | Severity | What it flags |
|---|---|---|---|
| `any-cast` | TypeScript | warning | `value as any` |
| `bool-literal-comparison` | Python, Go, Rust | warning | `x == True`, `x != false` |
| `bool-literal-comparison` | JavaScript, TypeScript | info | `x === true`, which is meaningful when `x` may be undefined |
| `dict-get-none-default` | Python | warning | `mapping.get(key, None)` |
| `discarded-result` | Go, Rust | info | `_ = call()`, `let _ = value;` |
| `double-cast-through-unknown` | TypeScript | warning | `value as unknown as T` |
| `double-negation-condition` | JavaScript, TypeScript | warning | `if (!!x)` |
| `empty-catch` | JavaScript, TypeScript | warning | `catch (error) {}` |
| `empty-error-branch` | Go, Rust | warning | `if err != nil {}`, `if let Err(e) = x {}` |
| `if-else-returns-bool` | all | warning | `if c { return true } else { return false }` |
| `len-truthiness` | Python | warning | `if len(items) > 0:` |
| `match-on-bool` | Rust | warning | `match flag { true => a, false => b }` |
| `range-len-loop` | Python | warning | `for i in range(len(items)):` |
| `redundant-bool-ternary` | Python, JavaScript, TypeScript | warning | `c ? true : false`, `True if c else False` |
| `redundant-nil-len-check` | Go | warning | `x != nil && len(x) > 0` |
| `rethrow-only-catch` | JavaScript, TypeScript | warning | `catch (e) { throw e; }` with no `finally` |
| `section-banner-comment` | all | info | `# ==========` |
| `swallowed-exception` | Python | warning | `except ...: pass` |

TypeScript rules also run on TSX, and JavaScript rules on JSX.

`tests/rules.rs` checks each rule against a fixture where it must fire and a fixture of similar
code where it must stay quiet. A rule without a firing case fails the suite.

## Counting decisions inherited from scb-check

These keep the numbers comparable, and some of them will surprise you:

- A file with a syntax error is skipped whole and listed under `skipped_files`.
- In Python, only definitions placed directly in a module, class or function body count as
  functions. One defined under an `if` or a `try` adds to the complexity of whatever contains it.
- In Python, two functions with the same qualified name count once. That happens when a function
  is redefined, and when two same-named modules live outside a package.
- In JavaScript and TypeScript, an anonymous function counts only when an enclosing declaration
  names it. A `function` expression is never counted by itself.
- A `switch` or `match` adds one path, however many arms it has.
- Complexity inside a closure or a nested function also counts toward the function around it.

## Limits

- The catalog has 17 rules. scb-check 0.2.0 ships 197 ast-grep rules for Python, so slopcheck
  flags fewer Python patterns today.
- A finding cannot be silenced from a comment in the source, and there is no configuration file.
  `--exclude` and `--no-rules` are the only controls.
- Rules see one file at a time. Unused functions, single-use helpers and other cross-file patterns
  are out of reach.
- The scores are structural proxies. Gabriel Orlanski's
  [post about the benchmark](https://gabeorlanski.github.io/posts/slop-code-bench) calls "slop"
  ill-defined, and a low score does not make code good.
- I have not measured the false-positive rate of any rule on real code.

## Development

```bash
cargo test                               # unit, parity, rule, Go and CLI tests
cargo clippy --all-targets -- -D warnings
scripts/refresh-parity-oracle.sh         # regenerate the expected numbers (needs uv)
scripts/compare-with-oracle.sh DIRECTORY # compare both tools on a real tree (needs uv and rsync)
```

The parity tests read the expected numbers from `tests/fixtures/parity-expected/`, so they run
without scb-check installed.

The four grammar crates are pinned to the versions scb-check 0.2.0 uses, because a newer grammar
produces different syntax trees. Run the comparison script before bumping one.

## Credits

The scores, the mass formula and the counting model are the work of Gabriel Orlanski and the
SlopCodeBench authors ([paper](https://arxiv.org/abs/2603.24755)). I learned the model by reading
scb-check, and no code or rule was copied from it. Rule matching is done by
[ast-grep](https://github.com/ast-grep/ast-grep) and parsing by
[tree-sitter](https://tree-sitter.github.io/tree-sitter/).

## License

MIT. See [LICENSE](LICENSE).
