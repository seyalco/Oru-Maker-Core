# Oru Maker Core Contributor & Agent Guidance

**Oru Maker Core** is the headless **Rust** packaging engine (`crates/oru-format`, `crates/oru-maker-core`), scriptable **CLI** (`crates/oru-maker-cli`), interactive **TUI** (`crates/oru-maker-tui`), and optional **`@oru/astro`** component kit for `.oru` interactive books.

**Strict Repository Boundaries:**
- **Do NOT build a desktop GUI inside this repository.** Visual book authoring, local media uploads, non-technical writing workflows, and standalone desktop UX belong exclusively to **[Oru-Studio](https://github.com/seyalco/Oru-Studio)**, which consumes `oru-maker-core` as its packaging engine.
- Reusable reading, sidecar state, and BYOK AI translation core crates live in **[Oru-Viewer-Core](https://github.com/seyalco/Oru-Viewer-Core)** (with **[Oru-Studio](https://github.com/seyalco/Oru-Studio)** as the flagship desktop/Android end-user app).

Before changing architecture, packaging rules, adapter boundaries, Astro project discovery, or feed schemas, read **[docs/foundation/](docs/foundation/README.md)** and **[docs/format-spec.md](docs/format-spec.md)**. If a proposed change conflicts with a recorded foundation decision, state the conflict explicitly and update that decision file in the same change—never bypass it silently.

## Non-Negotiable Architectural Invariants

1. **Pure Headless Core + Thin CLI & TUI Adapters:**
   - Keep all domain operations—Astro project inspection, build orchestration, offline search indexing, asset/font/link auditing, `manifest.json` synthesis and validation, deterministic `.oru` ZIP packaging, `--single-html` bundling, and `oru-feed.json` updates—inside `crates/oru-maker-core`.
   - `crates/oru-maker-cli` and `crates/oru-maker-tui` must remain thin adapters calling `oru-maker-core` with zero duplicated domain logic.
   - Every CLI subcommand must support `--json` structured output and deterministic exit codes so CI workflows, downstream GUIs (`Oru-Studio`), and AI coding agents can automate builds reliably.

2. **Standard Astro Source of Truth (Zero Proprietary Lock-In):**
   - An Oru project is always a standard Astro project (`package.json`, `astro.config.*`, `src/`) that runs unmodified with `astro dev` and `astro build` in any web browser.
   - Optional `@oru/astro` helper components (`<Quiz>`, `<Spoiler>`, `<CodeBlock>`, `<Math>`, `<WikiLink>`, `<MediaCard>`) must degrade gracefully to standard `localStorage` and semantic HTML/CSS whenever `window.oru` (Oru Viewer) is not present.

3. **Stream-Ready, Deterministic `.oru` Archives:**
   - Place `manifest.json` first in the `.oru` ZIP archive, sort remaining entries lexicographically, normalize file timestamps (`1980-01-01T00:00:00Z`) and modes (`0644`), and avoid host-dependent paths so identical inputs produce bit-for-bit identical `.oru` files and `SHA-256` hashes.
   - Compress text/markup/vector files (`.html`, `.css`, `.js`, `.mjs`, `.json`, `.svg`, `.vtt`, `.wasm`) with `Deflate` (`method = 8`).
   - Pack pre-compressed media and fonts (`.woff2`, `.woff`, `.ttf`, `.otf`, `.webp`, `.avif`, `.png`, `.jpg`, `.gif`, `.mp4`, `.webm`, `.mp3`, `.opus`, `.ogg`, `.m4a`) with `STORE` (`method = 0`) so **Oru Viewer** can serve `HTTP 206` byte-range requests directly from the archive without disk extraction.

4. **Explicit Offline Audit & Network Permission Transparency:**
   - Audit compiled HTML/CSS/JS inside `dist/` for root-absolute paths (`/assets/...` that break under sub-path or single-file resolution), broken internal links, missing cover/entry files, and external `http(s)://` URLs.
   - Local fonts and media should be bundled inside `site/` by default; when a creator intentionally embeds external origins (e.g., YouTube iframes or external font repositories), surface them clearly in the audit report and record approved origins in `manifest.permissions.network`.

5. **First-Class Multilingual & Persian/Arabic RTL Support:**
   - Templates, `@oru/astro` components, TUI/GUI views, and generated `manifest.locales` entries must treat `rtl` (Persian/Arabic, preserving `U+200C` ZWNJ and `<bdi>` isolation) and `ltr` as equal citizens using CSS logical properties and curated default font presets (e.g., `Vazirmatn` + `Inter` + `JetBrains Mono`).

6. **Open Archives & Permissive Apache-2.0 Licensing:**
   - Never add DRM, encryption locks, or code obfuscation to generated `.oru` or `.html` outputs. `oru-maker unpack` and `oru-maker inspect` must always be able to inspect and extract any valid `.oru` file cleanly.
   - Keep all repository code, `@oru/astro` packages, starter templates, and linked dependencies strictly compatible with **Apache-2.0** (never link GPL/AGPL crates into `oru-maker-core`, so third-party tools and commercial platforms can embed the packaging engine freely).

## Specialized Workspace Skills

Activate the matching skill in `skills/` (auto-discovered via `.agents/skills.json`) when working on its domain:

- `skills/astro-to-oru-packaging/SKILL.md` — Importing external Astro projects, relative-path & network auditing, `manifest.json` generation, deterministic `Deflate`/`STORE` `.oru` packaging, and `--single-html` export.
- `skills/oru-template-and-rtl-authoring/SKILL.md` — Designing Astro starter templates and `@oru/astro` interactive components with native dark/light themes, Persian/RTL typography, embedded fonts, and `window.oru` state fallback.
- `skills/oru-feed-publishing/SKILL.md` — Generating, updating, and verifying static `oru-feed.json` subscription feeds (`SHA-256` digests, semantic editions, serialized updates).

## Cross-Repository Contract Synchronization

`docs/format-spec.md` defines the shared `.oru` v1 wire contract between `Oru-Maker-Core` and `Oru-Viewer-Core`. Any schema extension must stay backward-compatible within `1.x` and must be updated in lockstep with `Oru-Viewer-Core/docs/format-spec.md`.
