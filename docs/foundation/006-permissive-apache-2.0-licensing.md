# 006 — Unified Permissive Apache-2.0 Licensing

- **Status:** Accepted (Supersedes the initial licensing clause in [005-static-feed-publishing-and-gpl.md](005-static-feed-publishing-and-gpl.md))
- **Date:** 2026-12-08

## Decision

All of Oru Maker—including `oru-format`, `oru-maker-core`, the CLI/TUI/GUI adapters, `packages/oru-astro`, and `templates/`—is licensed under the permissive **Apache License 2.0 (`Apache-2.0`)**.

## Why

- **Unrestricted embedding & ecosystem growth:** Publishing tools, LMS platforms, CI services, and custom editors must be able to embed `oru-maker-core` and `@oru/astro` directly—and build custom commercial or open-source `.oru` tools and viewers—without copyleft restrictions.
- **Single uniform license + express patent grant:** Moving from GPLv3 to **Apache-2.0** eliminates the need for separate dual-licensing rules between the packager and starter templates while providing an express patent grant and patent retaliation clause that bare MIT lacks.
- **Ecosystem consistency:** Matches the companion **[Oru-Viewer](https://github.com/seyalco/Oru-Viewer)** repository, the Rust/Tauri/Astro ecosystems, and `@seyalco`'s other flagship open-source projects.

## Rejected Alternatives

- **GPL-3.0-or-later / LGPL:** Restricts third-party platforms from embedding `oru-maker-core` or building custom commercial tooling around `.oru`.
- **MIT alone:** Permissive, but lacks Apache-2.0's explicit patent protection for format and protocol adopters.

## Consequences

- Keep `LICENSE` (`Apache-2.0`) at the repository root.
- Enforce permissive dependency compatibility (`cargo-deny` allowlist, zero linked GPL/AGPL dependencies) in CI.
