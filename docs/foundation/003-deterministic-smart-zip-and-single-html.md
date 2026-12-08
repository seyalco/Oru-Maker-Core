# 003 — Deterministic Smart-ZIP (`.oru`) + Optional `--single-html` Export

- **Status:** Accepted
- **Date:** 2026-12-08

## Decision

1. Oru Maker's primary output is a deterministic `.oru` ZIP container storing compressible markup/text with `Deflate` and pre-compressed fonts/media with `STORE` (`method = 0`), with normalized timestamps and sorted entries.
2. Oru Maker also offers an optional `--single-html` bundler that produces a standalone self-contained `.html` file for lightweight single-route handouts.

## Why

- Storing binary media and fonts with `STORE` allows **Oru Viewer** to seek and stream `HTTP 206` video/audio slices and load fonts directly from byte offsets inside `.oru` with zero temporary disk extraction, while `Deflate` shrinks HTML/CSS/JS/JSON/SVG dramatically.
- Deterministic entry ordering and timestamps make builds reproducible across machines, ensuring `SHA-256` hashes in `oru-feed.json` change only when actual book content changes.
- Providing `--single-html` alongside `.oru` satisfies casual browser-only sharing of short notes without compromising the scalability of multi-chapter, multilingual, media-rich `.oru` books.

## Rejected Alternatives

- **Single-file Base64 HTML as the sole format:** Breaks down on multi-page wikis, multilingual books, offline search indices, and large audio/video due to `33%` Base64 inflation and full-file DOM memory loading.
- **Compressing `.mp4`/`.woff2`/`.webp` with `Deflate` inside ZIP:** Saves `< 1%` space while forcing full-entry decompression before video seeking can begin.

## Consequences

- `oru-maker-core` classifies every asset by extension/MIME before writing ZIP entries and verifies reproducibility in automated tests.
