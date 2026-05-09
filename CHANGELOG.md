# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.0] - 2026-05-09

### Added

- `downstream <model>` subcommand: traverses `child_map` to find all dependent models
- `upstream <model>` subcommand: traverses `parent_map` to find all dependencies
- `--depth <N>` option: limits BFS traversal depth
- `--manifest <PATH>` option: specifies path to `manifest.json` (default: `manifest.json`)
- `--format list|tree|json` option: selects output format
- Tree formatter with `├──` / `└──` branch symbols
- JSON formatter outputting a flat array of model IDs
- Custom error types via `thiserror` for `ManifestNotFound`, `ParseError`, `ModelNotFound`
