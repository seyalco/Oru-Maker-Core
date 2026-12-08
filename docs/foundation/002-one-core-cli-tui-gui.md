# 002 — One Rust Core Driving CLI, TUI, and GUI Adapters

- **Status:** Accepted
- **Date:** 2026-12-08

## Decision

All inspection, build orchestration, offline auditing, manifest generation, `.oru` / `--single-html` packaging, and `oru-feed.json` publishing live in a single Rust library (`crates/oru-maker-core`) consumed by three thin adapters:
- **CLI** (`clap` with `--json` for CI and AI agents)
- **TUI** (`ratatui` for fast terminal workflows)
- **GUI** (`Tauri v2` for visual project import, metadata editing, live preview, and one-click export)

## Why

- Different creators work differently: developers and CI pipelines need deterministic CLI flags and JSON diagnostics, terminal power-users want a snappy TUI, and educators/novelists want an approachable GUI where they drop in an Astro project folder and receive a finished `.oru` file.
- Implementing all logic once in Rust guarantees identical validation rules, identical `SHA-256` archive outputs, and shared `oru-format` types with **Oru Viewer**—eliminating behavior drift across interfaces.

## Rejected Alternatives

- **Separate Python prototype or separate GUI-only Electron codebase:** Creates duplicate packaging implementations, slower archive generation, and inconsistent validation errors.

## Consequences

- Adapters may only translate user inputs into `oru-maker-core` requests and render structured events/diagnostics; domain logic in UI handlers is forbidden.
