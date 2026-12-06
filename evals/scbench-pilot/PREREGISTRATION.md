# Pilot design, written before any run

Date: 2026-12-06. Nothing below was changed after the first agent session started. Changes made
later, if any, are listed in `REPORT.md` with the reason.

## Question

Does an agent that runs `slopcheck check` before finishing each checkpoint deliver code with lower
verbosity and erosion on SlopCodeBench than the same agent without it, and does it keep passing the
tests?

## Arms

Both arms use the slop-code-bench harness at commit `de70a47`, problem catalog `v1.0` (commit
`4d38d30`), the `claude_code` agent with Claude Code 2.1.337, the model `opus-5` with
`thinking=high`, and the environment in `environment.yaml`. The slopcheck binary is mounted in the
container of both arms.

- Control: `prompts/control.jinja`, a copy of the benchmark's `just-solve.jinja`.
- Treatment: `prompts/treatment.jinja`, the same text plus one paragraph that tells the agent to run
  `slopcheck check`, fix what it reports and repeat, for at most three rounds.

The slopcheck binary is version 0.1.0 (tag `v0.1.0`, commit `8d0879f`), built in Debian trixie.

## Problems

Three problems, picked from the catalog listing before any run, one per difficulty level:

| Problem | Difficulty | Category | Checkpoints | Why |
|---|---|---|---|---|
| `code_search` | Easy | developer-tools | 5 | The benchmark's own `lite`, `variance` and `single_shot` subsets include it |
| `mvvault` | Medium | cli-tools | 6 | The benchmark's `lite_under20` subset includes it; long specification |
| `metric_transform_lang` | Hard | dsl | 5 | A hard problem with five checkpoints, enough to see erosion over time |

Left out on purpose: the problems that the benchmark's `KNOWN_ISSUES.md` names (`file_merger`,
`eve_market_tools`, `eve_industry`, `dynamic_buffer`, `execution_server`) and the web services,
whose tests depend on a server starting in time.

Each arm runs every checkpoint of the three problems twice: 16 checkpoints, 2 arms, 2 repetitions,
64 agent sessions.

## Measures

Per checkpoint, read from the harness output (`checkpoint_results.jsonl`):

- `verbosity` and `erosion`, computed by scb-check 0.1.3, the version the harness pins. slopcheck is
  not the judge.
- `strict_pass_rate`, `core_pass_rate` and `isolated_pass_rate`.
- Tokens (input, output, cache read, cache write), cost, steps and duration.

The runs use a Claude subscription token, so `cost` is the figure the Claude Code CLI reports from
its price table. It is an estimate of API cost, and no invoice exists to compare it with.

## How the result will be read

For each problem, the difference between arms is compared with the spread between the two
repetitions of the same arm. The conclusion is one of three:

1. slopcheck lowered slop and the tests held;
2. slopcheck lowered slop and the tests got worse;
3. the difference is not larger than the spread between repetitions.

A session that fails or hits a limit stays in the tables as a failure.

## Known limits, before looking at any number

- Two repetitions per arm give a range and nothing more. No significance test is planned.
- The treatment optimizes what the judge measures: slopcheck follows the counting model of
  scb-check. A lower score is the expected outcome and says little alone; the pass rates and the
  shape of the erosion curve carry the information.
- The harness seed does not reach Claude Code, so repetitions differ only by sampling.
- Claude Code runs with a limit of 100 turns per checkpoint in both arms. The treatment spends
  turns on the slopcheck rounds, so it can hit the limit first.
