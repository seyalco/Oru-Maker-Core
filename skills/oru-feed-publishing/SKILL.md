---
name: oru-feed-publishing
description: >-
  Implement, update, or verify static subscription feed generation
  (oru-feed.json), SHA-256 digest calculation, edition changelogs, and
  oru://subscribe deep-link / QR helpers in Oru Maker. Use when working on
  oru-maker feed commands or static CI publishing workflows.
---

# Static Subscription Feed Publishing (`oru-feed.json`)

Read [../../docs/format-spec.md](../../docs/format-spec.md) (Section 4: `oru-feed.json` v1), [../../docs/foundation/005-static-feed-publishing-and-gpl.md](../../docs/foundation/005-static-feed-publishing-and-gpl.md), and [../../docs/foundation/006-permissive-apache-2.0-licensing.md](../../docs/foundation/006-permissive-apache-2.0-licensing.md) first.

## Implementation Procedure

1. **Derive Truth Directly From the Built `.oru` Archive:**
   - Open the packaged `.oru` archive via `oru-format` to read its verified `manifest.id`, `manifest.title`, `manifest.edition`, and `manifest.published_at` rather than trusting disconnected CLI flags that could drift out of sync.
   - Compute exact `size_bytes` and lowercase hex `sha256` directly from the final `.oru` file on disk.
2. **Idempotent Feed Updates:**
   - When updating an existing `oru-feed.json`, match items by `id`. Refuse to overwrite an existing `(id, edition)` pair unless `--force` is explicitly passed or the new `edition` is strictly newer, preventing accidental silent hash mutations of already-published editions.
   - Update top-level `updated_at` in RFC 3339 UTC format (`YYYY-MM-DDTHH:MM:SSZ`) and write pretty-printed, deterministic JSON atomically via temp-file rename.
3. **Verify Before Deploy:**
   - `oru-maker feed verify` must validate the JSON schema of `oru-feed.json` and, when local artifact paths or `--check-remote` are supplied, verify every item's `size_bytes` and `sha256` against the actual `.oru` binary.

## Verification Checklist

- Test `oru-maker feed init`, `oru-maker feed update`, and `oru-maker feed verify --json` against single-book rolling updates and multi-volume series feeds.
- Confirm tampered `.oru` binaries or duplicate non-incremented `edition` strings fail verification with clear non-zero exit codes and structured JSON diagnostics.
