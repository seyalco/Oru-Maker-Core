# 005 — Static Subscription Publishing (`oru-feed.json`)

- **Status:** Accepted (Licensing clause superseded by [006-permissive-apache-2.0-licensing.md](006-permissive-apache-2.0-licensing.md))
- **Date:** 2026-12-08

## Decision

1. Oru Maker generates and updates static `oru-feed.json` files (with `SHA-256` digests, file sizes, and edition changelogs) deployable to any static file host—requiring zero dynamic server infrastructure.
2. *(Superseded)* The initial split GPLv3/MIT licensing clause has been superseded by **[006-permissive-apache-2.0-licensing.md](006-permissive-apache-2.0-licensing.md)**, unifying the entire repository under permissive **Apache-2.0**.

## Why

- Static feed files let novelists and educators publish censorship-resilient, low-cost subscription channels on GitHub Pages, GitHub Releases, Cloudflare R2/Pages, or S3 in seconds.

## Rejected Alternatives

- **Requiring a custom Oru registry server for publishing feeds:** Introduces hosting costs, single points of failure, and censorship bottlenecks.

## Consequences

- `oru-maker feed` reads metadata directly from built `.oru` archives and writes verified, deterministic `oru-feed.json` manifests ready for any static host.
