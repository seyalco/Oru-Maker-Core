# Foundation Decisions (`Oru-Maker`)

This folder records **why** Oru Maker is architected the way it is—not merely what exists in code today.

- **What** (current specs, crates, and packaging pipeline) lives in [../architecture.md](../architecture.md) and [../format-spec.md](../format-spec.md).
- **Why** (foundational trade-offs, rejected alternatives, and consequences) lives here.

## Maintenance Rules

1. Each decision is one numbered file with a status (`Accepted`, `Superseded`, or `Draft`), a date, and the sections **Decision / Why / Rejected Alternatives / Consequences**.
2. When a decision changes, mark the old file `Superseded` with a link to the new decision rather than deleting history.
3. Any contributor or AI agent proposing a change that contradicts an `Accepted` decision here must state the conflict explicitly and update the decision record in the same change.

## Index

| File | Topic | Key Decision |
| :--- | :--- | :--- |
| [001-standard-astro-not-custom-dsl.md](001-standard-astro-not-custom-dsl.md) | Authoring Source | Standard Astro projects are the authoring source of truth; no proprietary markup DSL or heavy canvas clone |
| [002-one-core-cli-tui-gui.md](002-one-core-cli-tui-gui.md) | Software Architecture | One Rust domain engine (`oru-maker-core`) driving CLI & TUI (GUI split into `Oru-Studio` in [007](007-headless-core-and-separate-studio.md)) |
| [003-deterministic-smart-zip-and-single-html.md](003-deterministic-smart-zip-and-single-html.md) | Packaging | Deterministic `.oru` ZIP (`Deflate` markup + `STORE` media) as canonical output, plus optional `--single-html` export |
| [004-offline-audit-and-declared-embeds.md](004-offline-audit-and-declared-embeds.md) | Portability & Security | Build-time relative-path normalization, default font embedding, and explicit `permissions.network` audit |
| [005-static-feed-publishing-and-gpl.md](005-static-feed-publishing-and-gpl.md) | Distribution | Static `oru-feed.json` publishing without backend servers (licensing clause superseded by [006](006-permissive-apache-2.0-licensing.md)) |
| [006-permissive-apache-2.0-licensing.md](006-permissive-apache-2.0-licensing.md) | Licensing | Unified permissive **Apache-2.0** license across core crates, CLI/TUI, `@oru/astro`, and starter templates |
| [007-headless-core-and-separate-studio.md](007-headless-core-and-separate-studio.md) | Repository Split | `Oru-Maker-Core` stays pure headless core + CLI/TUI; visual authoring studio moves to `Oru-Studio` |
