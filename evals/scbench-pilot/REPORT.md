# SlopCodeBench pilot: an agent with and without slopcheck

Date of the runs: 2026-12-06. Design: [`PREREGISTRATION.md`](PREREGISTRATION.md), committed before
the first run (`7b44efb`).

## Result

Of the three conclusions the design allowed, the pilot supports the first: slopcheck lowered slop
and the tests held, with one reservation about the tests.

- **Erosion** was 0.000 in all 32 treatment checkpoints. In the 30 control checkpoints the judge
  could measure, it ranged from 0.076 to 0.851. The difference is larger than the spread between
  repetitions in the three problems.
- **Verbosity** was lower in the treatment in the three problems (differences of -0.150, -0.137
  and -0.178). In `mvvault` and `metric_transform_lang` the difference is larger than the spread
  between repetitions. In `code_search` it is smaller: the two control repetitions differ by 0.194.
- **Tests:** in no problem is the difference in pass rate clearly larger than the spread between
  repetitions. Pooled over the three problems, though, the treatment passed fewer tests in both
  repetitions (1359 and 1370 of 1473) than the control did (1386 and 1372). The average gap is
  14.5 tests, about 1 percentage point, the same size as the control's own spread (14 tests). Four
  runs can't tell a 1-point drop from noise.
- **Cost:** the treatment cost US$ 249.64 and the control US$ 221.68 at the CLI's price table. The
  ranges of the two arms overlap (US$ 115.53 to 134.11 against US$ 95.68 to 126.00).

Erosion at exactly zero means the agent left no function above the complexity threshold the judge
counts. That is the circularity the design warned about, and it limits what the erosion number
proves. See [Limits](#limits).

## What ran

Both arms used the slop-code-bench harness at commit `de70a47`, problem catalog `v1.0` (commit
`4d38d30`, recorded in `raw/*/problem_catalog.json`), the `claude_code` agent with Claude Code
2.1.337, the model `opus-5` with `thinking=high`, and the same Docker environment with the
slopcheck 0.1.0 binary mounted. Each run's `config.yaml` records these settings and the full
prompt.

- Control: `prompts/control.jinja`, a copy of the benchmark's `just-solve.jinja`.
- Treatment: `prompts/treatment.jinja`, the same text plus one paragraph that tells the agent to
  run `slopcheck check . --exclude .venv`, fix what it reports and repeat, for at most three rounds.

The problems were chosen before any run, one per difficulty level: `code_search` (Easy, 5
checkpoints), `mvvault` (Medium, 6) and `metric_transform_lang` (Hard, 5). The reasons are in the
table of `PREREGISTRATION.md`. Each arm ran every checkpoint twice: 64 agent sessions.

The judge is scb-check 0.1.3, the version the harness pins and runs on each snapshot. Every row of
`checkpoint_results.jsonl` that has a score also has `scb_check_version: 0.1.3`. slopcheck did not
score anything.

All 64 sessions ended in state `ran`, with no agent error. The agent called `slopcheck check` in
all 32 treatment sessions and in none of the control sessions (`raw/result_events.jsonl`, field
`slopcheck_check_mentions`).

| Run | Checkpoints | Agent errors | Judge failures | Cost (USD) | Time (s) | Steps | Input | Output | Cache read | Cache write |
|---|---|---|---|---|---|---|---|---|---|---|
| control_rep1 | 16 | 0 | 2 | 95.68 | 20776 | 695 | 63388 | 938340 | 59307495 | 1538665 |
| control_rep2 | 16 | 0 | 0 | 126.00 | 23319 | 893 | 77050 | 1277227 | 102309890 | 1924627 |
| treatment_rep1 | 16 | 0 | 0 | 134.11 | 24754 | 937 | 58139 | 835108 | 53761478 | 1216840 |
| treatment_rep2 | 16 | 0 | 0 | 115.53 | 23785 | 704 | 83619 | 1585836 | 106614901 | 2215935 |
| all | 64 | 0 | 2 | 471.32 | 92635 | 3229 | 282196 | 4636511 | 321993764 | 6896067 |

"Judge failures" counts checkpoints with no verbosity and erosion. "Time" is the sum of session
durations; sessions of different problems ran in parallel.

## Failures and events that stay in the record

**The judge crashed on two control checkpoints.** For `mvvault` checkpoints 5 and 6 of
`control_rep1`, scb-check 0.1.3 exited with a `TokenError` ("unterminated string literal"), logged
in `logs/control_rep1.log` at 17:06:16 and 17:06:19. The agent's `mvault.py` holds the literal
characters U+2028 and U+2029 inside two string literals. Running scb-check 0.1.3 by hand on that
snapshot failed the same way under Python 3.12, 3.13 and 3.14. Those two checkpoints have test
results, cost and time, and no verbosity or erosion. No substitute value was computed. The means for
`mvvault` in `control_rep1` cover checkpoints 1 to 4 only. This is a defect in scb-check, which is
someone else's project; nothing was reported upstream, per the rule of publishing nothing outside
this repository. slopcheck 0.1.0 analyzed the same snapshot without error.

**Four sessions hit the 100-turn limit and then kept going.** Claude Code emitted
`error_max_turns` at 101 turns in `control_rep2` (`metric_transform_lang` 5) and in
`treatment_rep1` (`code_search` 5, `metric_transform_lang` 3 and 5). In each case the same session
log holds later `result` events with more turns and more cost, and the harness recorded the
checkpoint as `ran`. Why the session continued was not investigated. The costs in this report are
the harness totals, which include the continuation. Three of the four cases are in the treatment,
as the design predicted, all of them in repetition 1.

## Arms compared

Each cell is the mean over the checkpoints of one problem in one run. "Difference" is the mean of
the two treatment runs minus the mean of the two control runs. "Spread" is the absolute difference
between the two repetitions of one arm. "Ranges overlap" says whether the interval between the two
control values touches the interval between the two treatment values.

| Metric | Problem | Control rep 1 | Control rep 2 | Treatment rep 1 | Treatment rep 2 | Difference (T - C) | Spread control | Spread treatment | Ranges overlap |
|---|---|---|---|---|---|---|---|---|---|
| verbosity | code_search | 0.357 | 0.163 | 0.067 | 0.153 | -0.150 | 0.194 | 0.086 | no |
| verbosity | mvvault | 0.302 | 0.277 | 0.138 | 0.167 | -0.137 | 0.025 | 0.028 | no |
| verbosity | metric_transform_lang | 0.330 | 0.208 | 0.110 | 0.072 | -0.178 | 0.122 | 0.038 | no |
| erosion | code_search | 0.674 | 0.598 | 0.000 | 0.000 | -0.636 | 0.075 | 0.000 | no |
| erosion | mvvault | 0.678 | 0.255 | 0.000 | 0.000 | -0.466 | 0.423 | 0.000 | no |
| erosion | metric_transform_lang | 0.797 | 0.615 | 0.000 | 0.000 | -0.706 | 0.182 | 0.000 | no |

How to read it against the design's rule (difference compared with the spread between repetitions):

| Metric | Problem | Difference | Largest spread | Difference larger than spread |
|---|---|---|---|---|
| verbosity | `code_search` | -0.150 | 0.194 | no |
| verbosity | `mvvault` | -0.137 | 0.028 | yes |
| verbosity | `metric_transform_lang` | -0.178 | 0.122 | yes |
| erosion | `code_search` | -0.636 | 0.075 | yes |
| erosion | `mvvault` | -0.466 | 0.423 | yes, by 0.043 |
| erosion | `metric_transform_lang` | -0.706 | 0.182 | yes |

The control's erosion in `mvvault` moved a lot between repetitions (0.678 and 0.255). In repetition
1 the agent wrote one 3,361-line module with 94 functions and methods; in repetition 2 it wrote
8,755 lines with 717. The treatment's two repetitions both scored 0.000.

### Tests

| Metric | Problem | Control rep 1 | Control rep 2 | Treatment rep 1 | Treatment rep 2 | Difference (T - C) | Spread control | Spread treatment | Ranges overlap |
|---|---|---|---|---|---|---|---|---|---|
| strict_pass_rate | code_search | 0.959 | 0.973 | 0.957 | 0.983 | +0.004 | 0.014 | 0.026 | yes |
| strict_pass_rate | mvvault | 0.966 | 0.935 | 0.935 | 0.931 | -0.017 | 0.031 | 0.004 | yes |
| strict_pass_rate | metric_transform_lang | 0.947 | 0.947 | 0.942 | 0.945 | -0.004 | 0.000 | 0.004 | no |
| core_pass_rate | code_search | 0.961 | 0.975 | 0.961 | 0.975 | +0.000 | 0.014 | 0.014 | yes |
| core_pass_rate | mvvault | 1.000 | 0.918 | 0.918 | 0.918 | -0.041 | 0.082 | 0.000 | yes |
| core_pass_rate | metric_transform_lang | 1.000 | 1.000 | 1.000 | 1.000 | +0.000 | 0.000 | 0.000 | yes |
| isolated_pass_rate | code_search | 0.959 | 0.975 | 0.924 | 0.991 | -0.009 | 0.016 | 0.067 | yes |
| isolated_pass_rate | mvvault | 0.967 | 0.944 | 0.944 | 0.929 | -0.019 | 0.023 | 0.015 | yes |
| isolated_pass_rate | metric_transform_lang | 0.983 | 0.983 | 0.976 | 0.979 | -0.005 | 0.000 | 0.003 | no |

`strict_pass_rate` is passed tests over all tests of the checkpoint, including the tests of earlier
checkpoints. `core_pass_rate` covers the core tests only. `isolated_pass_rate` is the harness's rate
for the checkpoint's own tests (my reading of the harness documentation, not checked in its code).

The same data as test counts, summed over the checkpoints of each problem:

| Problem | Tests | Control rep 1 | Control rep 2 | Treatment rep 1 | Treatment rep 2 | Difference of means | Spread control | Spread treatment |
|---|---|---|---|---|---|---|---|---|
| `code_search` | 264 | 251 | 257 | 247 | 260 | -0.5 | 6 | 13 |
| `mvvault` | 601 | 580 | 560 | 560 | 556 | -12 | 20 | 4 |
| `metric_transform_lang` | 608 | 555 | 555 | 552 | 554 | -2 | 0 | 2 |
| all | 1473 | 1386 | 1372 | 1359 | 1370 | -14.5 | 14 | 11 |

Core tests passed, of 103: control 101 and 99, treatment 98 and 99.

`metric_transform_lang` sits on the boundary of the rule. The control passed 555 tests in both
repetitions and the treatment passed 3 and 1 fewer, so the difference (2 tests) equals the
treatment's spread (2 tests). In rates, the difference is -0.0038 against a spread of 0.0036.

In `mvvault`, `control_rep2` and `treatment_rep1` have the same pass rates at every checkpoint, and
`control_rep1` is the run that differs. That pattern points to a few tests that depend on how the
agent read the specification, more than to the tool (inference; the failing tests were not
compared by name).

### Cost, time and steps

| Metric | Problem | Control rep 1 | Control rep 2 | Treatment rep 1 | Treatment rep 2 | Difference (T - C) | Spread control | Spread treatment | Ranges overlap |
|---|---|---|---|---|---|---|---|---|---|
| cost | code_search | 5.390 | 5.760 | 6.110 | 9.518 | +2.239 | 0.370 | 3.408 | no |
| cost | mvvault | 4.829 | 6.249 | 4.766 | 3.651 | -1.330 | 1.420 | 1.115 | no |
| cost | metric_transform_lang | 7.952 | 11.941 | 14.993 | 9.207 | +2.153 | 3.989 | 5.785 | yes |
| duration | code_search | 989.716 | 1204.274 | 1218.429 | 1595.993 | +310.217 | 214.558 | 377.564 | no |
| duration | mvvault | 1156.085 | 1150.657 | 1060.962 | 904.583 | -170.599 | 5.429 | 156.380 | no |
| duration | metric_transform_lang | 1778.198 | 2078.704 | 2459.314 | 2075.538 | +338.975 | 300.506 | 383.776 | yes |
| steps | code_search | 38.600 | 42.000 | 43.600 | 46.400 | +4.700 | 3.400 | 2.800 | no |
| steps | mvvault | 41.500 | 48.667 | 41.500 | 28.667 | -10.000 | 7.167 | 12.833 | yes |
| steps | metric_transform_lang | 50.600 | 78.200 | 94.000 | 60.000 | +12.600 | 27.600 | 34.000 | yes |

Cost is the figure Claude Code reports from its price table (`total_cost_usd`), in US dollars per
checkpoint. The runs used a Claude subscription, so no invoice exists to compare it with. Duration
is in seconds.

Per arm, over 32 checkpoints:

| Arm | Cost (USD) | Cost per checkpoint | Session time (s) | Input tokens | Output tokens | Cache read | Cache write |
|---|---|---|---|---|---|---|---|
| Control | 221.68 | 6.93 | 44,095 | 140,438 | 2,215,567 | 161,617,385 | 3,463,292 |
| Treatment | 249.64 | 7.80 | 48,540 | 141,758 | 2,420,944 | 160,376,379 | 3,432,775 |

The treatment cost 12.6% more in total. In `mvvault` it cost less than the control in both
repetitions. The gap between the arms (US$ 27.96) is smaller than the control's own spread between
repetitions (US$ 30.32).

## Erosion over the checkpoints

![Erosion by checkpoint, four runs per problem](erosion.svg)

| Problem | Checkpoint | Control rep 1 | Control rep 2 | Treatment rep 1 | Treatment rep 2 |
|---|---|---|---|---|---|
| code_search | 1 | 0.581 | 0.462 | 0.000 | 0.000 |
| code_search | 2 | 0.579 | 0.353 | 0.000 | 0.000 |
| code_search | 3 | 0.779 | 0.796 | 0.000 | 0.000 |
| code_search | 4 | 0.726 | 0.706 | 0.000 | 0.000 |
| code_search | 5 | 0.705 | 0.675 | 0.000 | 0.000 |
| mvvault | 1 | 0.688 | 0.222 | 0.000 | 0.000 |
| mvvault | 2 | 0.670 | 0.076 | 0.000 | 0.000 |
| mvvault | 3 | 0.685 | 0.177 | 0.000 | 0.000 |
| mvvault | 4 | 0.668 | 0.327 | 0.000 | 0.000 |
| mvvault | 5 | n/a | 0.336 | 0.000 | 0.000 |
| mvvault | 6 | n/a | 0.391 | 0.000 | 0.000 |
| metric_transform_lang | 1 | 0.812 | 0.571 | 0.000 | 0.000 |
| metric_transform_lang | 2 | 0.851 | 0.576 | 0.000 | 0.000 |
| metric_transform_lang | 3 | 0.799 | 0.595 | 0.000 | 0.000 |
| metric_transform_lang | 4 | 0.775 | 0.675 | 0.000 | 0.000 |
| metric_transform_lang | 5 | 0.746 | 0.655 | 0.000 | 0.000 |

The control shows the benchmark's pattern in `code_search`: erosion rises from checkpoint 2 to 3 in
both repetitions (0.579 to 0.779 and 0.353 to 0.796) and stays high. In `metric_transform_lang` one
repetition starts high and drifts down and the other climbs. The treatment has no curve to read: it
is flat at zero from the first checkpoint, so the pilot shows the tool removing what the judge
counts, and says nothing about whether it slows a gradual decay.

## What the agent did to reach zero

Structure of the last checkpoint of each problem, from `checkpoint_results.jsonl` (fields `loc`,
`functions`, `methods`, `cc_max`, `cc_high_count`, `mean_func_loc`):

| Problem | Run | Lines of code | Functions + methods | Highest complexity | Functions above 10 | Mean function length |
|---|---|---|---|---|---|---|
| `code_search` 5 | control rep 1 | 3,971 | 100 | 81 | 12 | 19.3 |
| `code_search` 5 | control rep 2 | 6,206 | 303 | 55 | 21 | 13.3 |
| `code_search` 5 | treatment rep 1 | 3,509 | 225 | 9 | 0 | 9.0 |
| `code_search` 5 | treatment rep 2 | 4,623 | 383 | 9 | 0 | 8.0 |
| `mvvault` 6 | control rep 1 | 3,361 | 94 | 45 | 10 | 31.9 |
| `mvvault` 6 | control rep 2 | 8,755 | 717 | 103 | 13 | 10.3 |
| `mvvault` 6 | treatment rep 1 | 4,354 | 376 | 9 | 0 | 8.6 |
| `mvvault` 6 | treatment rep 2 | 4,148 | 276 | 10 | 0 | 6.9 |
| `metric_transform_lang` 5 | control rep 1 | 9,602 | 270 | 109 | 53 | 19.6 |
| `metric_transform_lang` 5 | control rep 2 | 11,878 | 400 | 39 | 64 | 16.3 |
| `metric_transform_lang` 5 | treatment rep 1 | 8,505 | 781 | 9 | 0 | 7.7 |
| `metric_transform_lang` 5 | treatment rep 2 | 7,608 | 484 | 10 | 0 | 7.5 |

Across all 32 treatment checkpoints, no function has cyclomatic complexity above 10 (the sum of
`cc_high_count` is 0 and the highest `cc_max` is 10) and the judge found no cloned lines
(`cloned_pct` is 0). In the control the highest `cc_max` is 109. The treatment's code is made of
more and shorter functions. It is not longer for that: in three of the six last checkpoints it has
fewer lines than both control runs of the same problem, and in none does it have more than both.

## Limits

**Sample size.** Three problems of 36, 16 checkpoints of 196, two repetitions per arm. Two
repetitions give a range and nothing more, and no significance test was run. The control's erosion
in `mvvault` moved by 0.423 between repetitions, which shows how wide that range can be. The
problems were picked by hand, one per difficulty level, and are not a random sample.

**Circularity.** slopcheck counts what scb-check counts: functions above complexity 10, cloned
blocks and the verbosity rules. The treatment prompt tells the agent to fix what slopcheck reports,
so the agent optimized the judge's metric directly, and erosion at exactly 0.000 with every function
at complexity 10 or less is what that looks like. The pilot shows that an agent can use the tool to
satisfy this judge at about the same pass rate. It does not show that the resulting code is easier
to maintain: nobody read the code, and splitting a function to get under a threshold can move
complexity around without removing it. A judge that does not share the tool's counting model (the
benchmark's LLM rubric, or human review) would be needed to claim more.

**Tests.** The treatment passed fewer tests than the control in both repetitions, by about 1
percentage point on average. The pilot can't separate that from repetition noise, and it can't rule
it out.

**Repetitions are not independent of the day.** The harness seed (42 in every run) does not reach
Claude Code, so repetitions differ only by sampling. Repetition 2 started while the last
checkpoint of each repetition-1 run was still going, so up to eight sessions ran at once instead of
six.

**The turn limit was not a hard stop.** See the events above. The treatment spends turns on the
slopcheck rounds, and three of its 32 sessions crossed 100 turns against one of the control's 32.

**Cost is a price-table figure.** It comes from the CLI's `total_cost_usd` on a subscription login.
About 96% of the tokens are cache reads, so the real API cost depends on cache pricing and cache
hits that another setup may not reproduce.

**Cost of the full benchmark.** The pilot measured US$ 6.93 per checkpoint in the control and
US$ 7.80 in the treatment. Multiplied by the 196 checkpoints of catalog `v1.0`, one pass costs about
US$ 1,358 for the control and US$ 1,529 for the treatment, about US$ 2,887 for one repetition of
both arms and about US$ 5,774 for two. Session time scales to about 75 hours for the control and 83
hours for the treatment per pass, before parallelism. These are extrapolations from three
hand-picked problems, whose mean cost per checkpoint ranged from US$ 3.65 to US$ 14.99 across runs,
so the real figure could be far from them.

## Deviations from the design

- **Cost.** The estimate made before the runs was US$ 110 for the 64 sessions, from the benchmark
  repository's reference of about US$ 1.70 per checkpoint. The measured total is US$ 471.32, 4.3
  times the estimate. The estimate was discussed before the runs and is not recorded in a file in
  this folder. The runs went ahead on a Claude subscription, so no extra money was charged, and
  repetition 2 started only after the overrun was reported and approved.
- **Concurrency.** Repetition 2 overlapped the end of repetition 1, as described above.
- **Extra column.** "Ranges overlap" in the tables was not in the design. The conclusions use the
  rule the design stated.

Nothing in slopcheck's code changed during the experiment: both arms used the 0.1.0 binary built
from tag `v0.1.0`. No slopcheck defect turned up in the runs, so no issue was opened.

## Where each number comes from

| Number | File |
|---|---|
| Verbosity, erosion, pass rates, test counts, cost, time, steps, tokens, code structure | `raw/<arm>_rep<n>/checkpoint_results.jsonl` |
| Run totals as the harness summarized them | `raw/<arm>_rep<n>/result.json` |
| Agent, model, prompt, environment, catalog version | `raw/<arm>_rep<n>/config.yaml`, `environment.yaml`, `problem_catalog.json` |
| Turn-limit events and slopcheck calls | `raw/result_events.jsonl`, extracted from each session's `agent/stdout.jsonl` |
| Judge crash | `logs/control_rep1.log` |
| The code the judge scored | `raw/<arm>_rep<n>/snapshots.tar.gz` |

`python3 analyze.py --svg erosion.svg` rebuilds the tables and the chart from those files. The
harness wrote about 190 MB in total; the session transcripts, per-file quality reports and test
logs are not versioned.

## Every checkpoint

| Problem | Checkpoint | Arm | Rep | Verbosity | Erosion | Strict | Core | Isolated | Cost (USD) | Time (s) | Steps | Input | Output | Cache read | Cache write |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| code_search | 1 | control | 1 | 0.511 | 0.581 | 1.000 | 1.000 | 1.000 | 0.96 | 144 | 7 | 3702 | 10833 | 266727 | 53872 |
| code_search | 2 | control | 1 | 0.477 | 0.579 | 0.960 | 1.000 | 1.000 | 0.91 | 150 | 14 | 4155 | 10839 | 682846 | 28076 |
| code_search | 3 | control | 1 | 0.308 | 0.779 | 0.936 | 0.875 | 0.864 | 12.04 | 2596 | 85 | 7479 | 142469 | 13072447 | 190423 |
| code_search | 4 | control | 1 | 0.279 | 0.726 | 0.947 | 0.929 | 0.964 | 3.71 | 721 | 23 | 4288 | 63907 | 2091190 | 104029 |
| code_search | 5 | control | 1 | 0.207 | 0.705 | 0.952 | 1.000 | 0.966 | 9.33 | 1337 | 64 | 5354 | 110394 | 9191778 | 194517 |
| code_search | 1 | control | 2 | 0.133 | 0.462 | 1.000 | 1.000 | 1.000 | 0.65 | 141 | 9 | 3812 | 9711 | 380458 | 19713 |
| code_search | 2 | control | 2 | 0.068 | 0.353 | 0.960 | 1.000 | 1.000 | 0.77 | 160 | 10 | 4051 | 11844 | 437271 | 23051 |
| code_search | 3 | control | 2 | 0.197 | 0.796 | 0.936 | 0.875 | 0.909 | 9.36 | 2780 | 64 | 5763 | 130557 | 8765883 | 168279 |
| code_search | 4 | control | 2 | 0.219 | 0.706 | 0.987 | 1.000 | 1.000 | 6.20 | 1220 | 45 | 4860 | 97593 | 4710186 | 138110 |
| code_search | 5 | control | 2 | 0.196 | 0.675 | 0.981 | 1.000 | 0.966 | 11.82 | 1720 | 82 | 6026 | 124999 | 12895621 | 222157 |
| code_search | 1 | treatment | 1 | 0.061 | 0.000 | 1.000 | 1.000 | 1.000 | 1.15 | 306 | 16 | 4039 | 19080 | 778756 | 26768 |
| code_search | 2 | treatment | 1 | 0.049 | 0.000 | 1.000 | 1.000 | 1.000 | 1.29 | 283 | 18 | 4158 | 18317 | 949108 | 34077 |
| code_search | 3 | treatment | 1 | 0.091 | 0.000 | 0.936 | 0.875 | 0.864 | 6.14 | 1491 | 37 | 4753 | 100529 | 4341302 | 142998 |
| code_search | 4 | treatment | 1 | 0.076 | 0.000 | 0.947 | 0.929 | 0.964 | 6.30 | 1495 | 36 | 4983 | 104082 | 4383140 | 147955 |
| code_search | 5 | treatment | 1 | 0.058 | 0.000 | 0.904 | 1.000 | 0.793 | 15.66 | 2518 | 111 | 78 | 3225 | 819990 | 3807 |
| code_search | 1 | treatment | 2 | 0.227 | 0.000 | 1.000 | 1.000 | 1.000 | 0.84 | 195 | 9 | 3754 | 15604 | 414900 | 22467 |
| code_search | 2 | treatment | 2 | 0.208 | 0.000 | 0.960 | 1.000 | 1.000 | 0.90 | 182 | 13 | 4028 | 12828 | 608977 | 25568 |
| code_search | 3 | treatment | 2 | 0.155 | 0.000 | 0.979 | 0.875 | 0.955 | 5.88 | 1232 | 34 | 4883 | 102418 | 4115068 | 123411 |
| code_search | 4 | treatment | 2 | 0.093 | 0.000 | 0.987 | 1.000 | 1.000 | 17.15 | 3292 | 81 | 5796 | 265423 | 15997389 | 248733 |
| code_search | 5 | treatment | 2 | 0.081 | 0.000 | 0.990 | 1.000 | 1.000 | 22.82 | 3079 | 95 | 6160 | 262606 | 25159653 | 364339 |
| mvvault | 1 | control | 1 | 0.380 | 0.688 | 0.946 | 1.000 | 0.946 | 1.42 | 304 | 10 | 3780 | 21856 | 473801 | 61365 |
| mvvault | 2 | control | 1 | 0.309 | 0.670 | 0.955 | 1.000 | 0.967 | 3.15 | 749 | 23 | 4389 | 54850 | 1882467 | 81248 |
| mvvault | 3 | control | 1 | 0.242 | 0.685 | 0.965 | 1.000 | 0.979 | 5.26 | 1427 | 44 | 4935 | 70611 | 4553530 | 119531 |
| mvvault | 4 | control | 1 | 0.277 | 0.668 | 0.968 | 1.000 | 0.975 | 7.82 | 1839 | 62 | 6318 | 94236 | 7801188 | 152938 |
| mvvault | 5 | control | 1 | n/a | n/a | 0.962 | 1.000 | 0.933 | 5.47 | 1045 | 55 | 5120 | 62047 | 5568965 | 111119 |
| mvvault | 6 | control | 1 | n/a | n/a | 1.000 | 1.000 | 1.000 | 5.86 | 1572 | 55 | 2 | 161 | 150172 | 1334 |
| mvvault | 1 | control | 2 | 0.295 | 0.222 | 0.946 | 1.000 | 0.946 | 1.60 | 546 | 15 | 4589 | 29144 | 867065 | 41516 |
| mvvault | 2 | control | 2 | 0.279 | 0.076 | 0.896 | 0.800 | 0.833 | 3.51 | 855 | 26 | 4576 | 56508 | 2362695 | 89208 |
| mvvault | 3 | control | 2 | 0.243 | 0.177 | 0.922 | 1.000 | 0.958 | 4.36 | 1139 | 35 | 4812 | 59444 | 3518583 | 108703 |
| mvvault | 4 | control | 2 | 0.277 | 0.327 | 0.929 | 0.909 | 0.950 | 9.33 | 1489 | 73 | 7889 | 102758 | 10013154 | 171652 |
| mvvault | 5 | control | 2 | 0.276 | 0.336 | 0.941 | 1.000 | 1.000 | 12.30 | 1723 | 95 | 28 | 1559 | 452956 | 581 |
| mvvault | 6 | control | 2 | 0.292 | 0.391 | 0.976 | 0.800 | 0.976 | 6.40 | 1152 | 48 | 6269 | 89587 | 5280768 | 148915 |
| mvvault | 1 | treatment | 1 | 0.219 | 0.000 | 0.946 | 1.000 | 0.946 | 1.73 | 538 | 17 | 3962 | 31148 | 993296 | 43349 |
| mvvault | 2 | treatment | 1 | 0.175 | 0.000 | 0.896 | 0.800 | 0.833 | 2.05 | 541 | 15 | 4186 | 37252 | 1011982 | 59522 |
| mvvault | 3 | treatment | 1 | 0.109 | 0.000 | 0.922 | 1.000 | 0.958 | 8.54 | 1621 | 77 | 2 | 226 | 173782 | 2225 |
| mvvault | 4 | treatment | 1 | 0.111 | 0.000 | 0.929 | 0.909 | 0.950 | 5.93 | 1129 | 48 | 825 | 1784 | 466321 | 1142 |
| mvvault | 5 | treatment | 1 | 0.108 | 0.000 | 0.941 | 1.000 | 1.000 | 5.81 | 1314 | 51 | 6958 | 73949 | 5290536 | 128032 |
| mvvault | 6 | treatment | 1 | 0.109 | 0.000 | 0.976 | 0.800 | 0.976 | 4.53 | 1222 | 41 | 5360 | 64127 | 3753556 | 102721 |
| mvvault | 1 | treatment | 2 | 0.247 | 0.000 | 0.946 | 1.000 | 0.946 | 0.96 | 276 | 8 | 3728 | 19449 | 390335 | 26032 |
| mvvault | 2 | treatment | 2 | 0.236 | 0.000 | 0.896 | 0.800 | 0.833 | 2.39 | 671 | 21 | 4337 | 40856 | 1472967 | 60662 |
| mvvault | 3 | treatment | 2 | 0.154 | 0.000 | 0.922 | 1.000 | 0.958 | 4.22 | 1268 | 27 | 4883 | 71653 | 2704481 | 105314 |
| mvvault | 4 | treatment | 2 | 0.129 | 0.000 | 0.923 | 0.909 | 0.925 | 4.42 | 988 | 36 | 5299 | 61865 | 3545160 | 107476 |
| mvvault | 5 | treatment | 2 | 0.119 | 0.000 | 0.924 | 1.000 | 0.933 | 5.72 | 1250 | 44 | 5269 | 77678 | 4806445 | 134890 |
| mvvault | 6 | treatment | 2 | 0.114 | 0.000 | 0.976 | 0.800 | 0.976 | 4.20 | 975 | 36 | 4926 | 58695 | 3305659 | 105195 |
| metric_transform_lang | 1 | control | 1 | 0.344 | 0.812 | 1.000 | 1.000 | 1.000 | 2.97 | 660 | 17 | 3962 | 53813 | 1280765 | 96732 |
| metric_transform_lang | 2 | control | 1 | 0.350 | 0.851 | 1.000 | 1.000 | 1.000 | 4.98 | 1246 | 21 | 4337 | 96307 | 2437647 | 133365 |
| metric_transform_lang | 3 | control | 1 | 0.341 | 0.799 | 0.994 | 1.000 | 0.985 | 8.99 | 2148 | 67 | 2 | 138 | 201460 | 1594 |
| metric_transform_lang | 4 | control | 1 | 0.316 | 0.775 | 0.783 | 1.000 | 0.968 | 10.44 | 3237 | 59 | 5563 | 145694 | 9425434 | 206209 |
| metric_transform_lang | 5 | control | 1 | 0.298 | 0.746 | 0.959 | 1.000 | 0.962 | 12.37 | 1600 | 89 | 2 | 185 | 227078 | 2313 |
| metric_transform_lang | 1 | control | 2 | 0.178 | 0.571 | 1.000 | 1.000 | 1.000 | 4.12 | 1158 | 22 | 4092 | 84360 | 2017048 | 98245 |
| metric_transform_lang | 2 | control | 2 | 0.186 | 0.576 | 1.000 | 1.000 | 1.000 | 7.20 | 1597 | 39 | 4912 | 114785 | 5245795 | 168453 |
| metric_transform_lang | 3 | control | 2 | 0.206 | 0.595 | 0.994 | 1.000 | 0.985 | 11.46 | 2480 | 83 | 5947 | 134974 | 12134533 | 199340 |
| metric_transform_lang | 4 | control | 2 | 0.235 | 0.675 | 0.783 | 1.000 | 0.968 | 13.44 | 2557 | 74 | 6046 | 165029 | 13769288 | 239638 |
| metric_transform_lang | 5 | control | 2 | 0.233 | 0.655 | 0.959 | 1.000 | 0.962 | 23.48 | 2601 | 173 | 3378 | 64375 | 19458586 | 87066 |
| metric_transform_lang | 1 | treatment | 1 | 0.093 | 0.000 | 1.000 | 1.000 | 1.000 | 4.89 | 1305 | 35 | 4637 | 80043 | 3663422 | 103544 |
| metric_transform_lang | 2 | treatment | 1 | 0.112 | 0.000 | 0.990 | 1.000 | 0.981 | 8.53 | 1953 | 49 | 5960 | 122291 | 7440288 | 171949 |
| metric_transform_lang | 3 | treatment | 1 | 0.112 | 0.000 | 0.994 | 1.000 | 0.985 | 19.40 | 2394 | 136 | 78 | 2072 | 794726 | 2461 |
| metric_transform_lang | 4 | treatment | 1 | 0.109 | 0.000 | 0.779 | 1.000 | 0.952 | 14.78 | 2678 | 88 | 7557 | 171556 | 16128361 | 238870 |
| metric_transform_lang | 5 | treatment | 1 | 0.123 | 0.000 | 0.946 | 1.000 | 0.962 | 27.36 | 3965 | 162 | 603 | 5427 | 2772912 | 7420 |
| metric_transform_lang | 1 | treatment | 2 | 0.057 | 0.000 | 1.000 | 1.000 | 1.000 | 3.48 | 1017 | 23 | 4268 | 68564 | 1900528 | 79770 |
| metric_transform_lang | 2 | treatment | 2 | 0.068 | 0.000 | 0.990 | 1.000 | 0.981 | 8.61 | 2257 | 52 | 5740 | 122902 | 7535937 | 174568 |
| metric_transform_lang | 3 | treatment | 2 | 0.073 | 0.000 | 0.994 | 1.000 | 0.985 | 11.11 | 2349 | 71 | 6438 | 135804 | 11131852 | 211387 |
| metric_transform_lang | 4 | treatment | 2 | 0.076 | 0.000 | 0.783 | 1.000 | 0.968 | 10.33 | 2187 | 59 | 6602 | 138187 | 9446867 | 211846 |
| metric_transform_lang | 5 | treatment | 2 | 0.086 | 0.000 | 0.959 | 1.000 | 0.962 | 12.50 | 2567 | 95 | 7508 | 131304 | 14078683 | 214277 |

