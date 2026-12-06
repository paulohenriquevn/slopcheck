# Changelog

All notable changes to slopcheck are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-06

### Added

- `slopcheck check` reports verbosity, erosion and cognitive erosion for Python, JavaScript, TypeScript, TSX, Go and Rust (#1)
- Duplicated blocks are found across files, ignoring differences in names and literal values (#1)
- Rule catalog with 17 rules, listed by `slopcheck rules` (#1)
- JSON and SARIF 2.1.0 output with `--format` (#1)
- `--max-erosion` and `--max-verbosity` make `check` exit with code 1 when a score is above the limit (#1)
- `--exclude`, `--no-rules`, `--include-info` and `--no-gitignore` control what is analyzed (#1)
