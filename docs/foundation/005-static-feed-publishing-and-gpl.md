# 005 — Static Subscription Publishing & Dual-Clean GPL-3.0 Licensing

- **Status:** Accepted
- **Date:** 2026-12-08

## Decision

1. Oru Maker generates and updates static `oru-feed.json` files (with `SHA-256` digests, file sizes, and edition changelogs) deployable to any static file host—requiring zero dynamic server infrastructure.
2. Oru Maker (`CLI`, `TUI`, `GUI`, `oru-maker-core`) is licensed under **GPL-3.0-or-later**, while starter templates and `@oru/astro` client snippets bundled into creators' books carry a permissive **MIT / 0BSD** license.

## Why

- Static feed files let novelists and educators publish censorship-resilient, low-cost subscription channels on GitHub Pages, GitHub Releases, Cloudflare R2/Pages, or S3 in seconds.
- Licensing the Oru Maker toolchain under **GPL-3.0-or-later** protects the open ecosystem, while permissive licensing on the tiny `@oru/astro` template runtime removes any legal ambiguity so creators can publish their `.oru` books under Creative Commons, proprietary commercial terms, or any license they choose.

## Rejected Alternatives

- **Requiring a custom Oru registry server for publishing feeds:** Introduces hosting costs, single points of failure, and censorship bottlenecks.

## Consequences

- Keep `LICENSE` (`GPL-3.0-or-later`) at the repository root and place explicit `LICENSE-MIT` / `0BSD` headers inside `packages/oru-astro` and `templates/`.
