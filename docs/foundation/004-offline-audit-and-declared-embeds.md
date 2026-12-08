# 004 — Build-Time Offline Audit, Embedded Typography & Declared Network Embeds

- **Status:** Accepted
- **Date:** 2026-12-08

## Decision

During packaging, Oru Maker audits compiled HTML/CSS/JS to ensure all internal routes, scripts, images, and embedded fonts resolve offline via relative paths inside `site/`, while requiring any intentional external `https://` origins (such as YouTube embeds or remote font links) to be surfaced and explicitly listed in `manifest.permissions.network`.

## Why

- Many standard Astro setups emit root-absolute `/_astro/...` URLs or accidental CDN dependencies that silently fail when opened offline or inside a sandboxed custom protocol. Catching and normalizing these at package time prevents broken books in the wild.
- Creators deserve full freedom to either embed `.woff2` fonts directly inside their book (recommended default in Oru starter templates for guaranteed offline typography) or link remote fonts/YouTube videos—provided external network origins are declared transparently so **Oru Viewer** can enforce a tight, honest CSP.

## Rejected Alternatives

- **Unchecked `dist/` zipping without HTML/CSS auditing:** Produces archives that work on `localhost:4321` while online, then break offline or under strict CSP in the reader.

## Consequences

- Every `oru-maker check` and `oru-maker pack` run emits a structured offline & network permission report before sealing the `.oru` archive.
