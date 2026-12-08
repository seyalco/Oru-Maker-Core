# 007 — Headless Core & CLI/TUI Here; Visual Desktop Authoring Moves to `Oru-Studio`

- **Status:** Accepted (Supersedes the GUI adapter portion of [002-one-core-cli-tui-gui.md](002-one-core-cli-tui-gui.md))
- **Date:** 2026-12-08

## Decision

1. This repository is renamed **`Oru-Maker-Core`** and stays strictly **headless**: the reusable Rust engine (`oru-format`, `oru-maker-core`), scriptable CLI (`oru-maker` with `--json`), lightweight TUI (`ratatui`), and `@oru/astro` component kit.
2. Visual desktop authoring, non-technical writing workflows, local media library uploads, and the hackable base Astro book studio live in a dedicated companion repository: **[Oru-Studio](https://github.com/seyalco/Oru-Studio)**, which consumes `oru-maker-core` directly.

## Why

- Separating `Oru-Maker-Core` from `Oru-Studio` makes repository intent unmistakable to both human contributors and AI coding agents: `Oru-Maker-Core` focuses 100% on deterministic packaging, auditing, format compliance, CLI/CI ergonomics, and library stability without GUI framework bloat or WebKit dependencies.
- `Oru-Studio` can evolve rapidly as a zero-friction desktop authoring studio for non-technical educators, novelists, and personal archive keepers—with its own hackable base template that anyone can fork—while delegating all `.oru` packaging, auditing, and `oru-feed.json` publishing cleanly to `oru-maker-core`.

## Consequences

- Removed `apps/maker-gui` from `Oru-Maker-Core`; visual studio development proceeds in `Oru-Studio`.
- Keep `oru-maker-core`'s Rust APIs and CLI `--json` contracts clean and stable as downstream integration surfaces.
