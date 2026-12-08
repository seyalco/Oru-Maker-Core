---
name: astro-to-oru-packaging
description: >-
  Import, audit, build, and package an Astro static project into a deterministic
  .oru archive (or optional --single-html export) through crates/oru-maker-core.
  Use whenever implementing or debugging Astro project inspection, relative-path
  rewriting, offline/network auditing, manifest.json synthesis, or ZIP creation.
---

# Astro-to-`.oru` Packaging Pipeline

Read [../../docs/format-spec.md](../../docs/format-spec.md), [../../docs/architecture.md](../../docs/architecture.md), and [../../docs/foundation/003-deterministic-smart-zip-and-single-html.md](../../docs/foundation/003-deterministic-smart-zip-and-single-html.md) before modifying the packaging pipeline.

## Implementation Procedure

1. **Inspect & Build Without Mutating Author Source:**
   - Detect the project's package manager (`pnpm-lock.yaml`, `package-lock.json`, `bun.lock*`, `yarn.lock`) and verify Astro static output (`output: 'static'`). Reject SSR-only projects with an actionable diagnostic code.
   - Run the Astro production build into an isolated build staging directory and optionally index HTML pages with Pagefind into `site/pagefind/`.
2. **Audit Paths, Fonts, Links & External Origins:**
   - Parse generated `.html` and `.css` files to verify all internal routes, scripts, stylesheets, images, and embedded fonts resolve inside `site/` via clean relative paths (normalizing `/_astro/...` references in staged output if needed, never editing `src/`).
   - Collect every external `http://` or `https://` origin referenced in `<iframe src>`, `<link href>`, `<script src>`, `<img/video/audio src>`, or CSS `@import` / `url(...)`.
   - Flag unapproved external origins in the audit report; write approved `https://` embed origins (e.g., `https://www.youtube-nocookie.com`) to `manifest.permissions.network`.
3. **Validate `manifest.json` & Pack Deterministically:**
   - Validate `manifest.json` against the v1 schema (`oru_version: "1.0"`, stable `id`, existing `entry`, valid `locales` entries, safe relative paths).
   - Write `manifest.json` as entry `#0` in the `.oru` ZIP archive, sort remaining entries lexicographically, normalize timestamps (`1980-01-01T00:00:00Z`) and file modes (`0644`), and strip extra OS metadata.
   - Use `Deflate` for text/markup/SVG/JSON/JS/CSS/WASM and `STORE` (`method = 0`) for pre-compressed binary media and fonts (`.woff2`, `.ttf`, `.otf`, `.webp`, `.avif`, `.png`, `.jpg`, `.gif`, `.mp4`, `.webm`, `.opus`, `.mp3`, `.m4a`).
4. **Keep Adapters Thin:**
   - Expose all operations from `oru-maker-core` with structured diagnostics so CLI (`--json`), TUI, and GUI report identical warnings and produce identical `SHA-256` outputs.

## Verification Checklist

- Build the same fixture project twice in separate directories and assert byte-for-byte identical `.oru` `SHA-256` hashes.
- Inspect ZIP entry headers (`oru-maker inspect --json`) to confirm `manifest.json` is entry `#0`, `.html`/`.css` use `Deflate`, and `.woff2`/`.mp4`/`.webp` use `STORE`.
- Verify `--single-html` produces a self-contained HTML file with zero broken local asset requests when opened via `file://` in a browser.
