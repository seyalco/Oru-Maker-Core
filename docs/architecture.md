# Oru Maker Architecture

Oru Maker follows a strict **One Core, Three Adapters** architecture in **Rust**, paired with an optional, zero-lock-in **`@oru/astro`** JavaScript/TypeScript companion package and starter templates.

---

## 1. High-Level Pipeline Diagram

```mermaid
flowchart TB
    subgraph Adapters["Thin Interface Adapters"]
        CLI["oru-maker CLI (clap + --json)"]
        TUI["oru-maker TUI (ratatui interactive dashboard)"]
        GUI["Oru Maker Studio GUI (Tauri v2 visual packager)"]
    end

    subgraph Core["Rust Domain Engine (crates/oru-maker-core)"]
        INSPECT["1. Astro Project Inspector & Config Analyzer"]
        BUILD["2. Build & Offline Search Orchestrator (Astro + Pagefind)"]
        AUDIT["3. Offline Asset, Font & Network Permission Auditor"]
        MANIFEST["4. manifest.json Synthesizer & Schema Validator"]
        PACK["5. Deterministic .oru Packager (Deflate + STORE) & --single-html Bundler"]
        FEED["6. Static Subscription Publisher (oru-feed.json + SHA-256)"]
    end

    subgraph Kit["Authoring Ecosystem (packages/)"]
        ASTRO_KIT["@oru/astro Components & window.oru Fallback Bridge"]
        TEMPLATES["Starter Templates (Course, Serialized Novel, Multilingual Wiki)"]
    end

    CLI --> Core
    TUI --> Core
    GUI --> Core
    INSPECT --> BUILD --> AUDIT --> MANIFEST --> PACK --> FEED
    TEMPLATES --> INSPECT
    ASTRO_KIT --> TEMPLATES
```

---

## 2. Repository & Crate Layout

| Path | Responsibility |
| :--- | :--- |
| `crates/oru-format` | Shared `.oru` v1 types (`manifest.json` & `oru-feed.json` serde models, schema validators, path-safety checks, `Deflate`/`STORE` classification rules) synchronized with **[Oru-Viewer](https://github.com/seyalco/Oru-Viewer)**. |
| `crates/oru-maker-core` | Pure Rust library implementing project discovery, Astro build runner, Pagefind offline search indexer, HTML/CSS link & network auditor, deterministic ZIP writer, single-file HTML inliner, and `oru-feed.json` generator. Emits structured progress events and machine-readable diagnostics (`file`, `line`, `severity`, `code`, `hint`). |
| `crates/oru-maker-cli` | Headless CLI (`init`, `import`, `check`, `pack`, `unpack`, `inspect`, `feed`, `tui`) with `--json` output for CI pipelines, GitHub Actions, and AI agents. |
| `crates/oru-maker-tui` | Full-terminal interactive interface (`ratatui` + `crossterm`) for browsing project audit reports, editing manifest metadata, triggering builds, and updating subscription feeds over SSH or local terminals. |
| `apps/maker-gui` | Lightweight cross-platform desktop GUI (**Tauri v2**) offering drag-and-drop Astro folder import, visual `manifest.json` & TOC editor, embedded live preview (`window.oru` simulator), one-click `.oru` / `.html` export, and subscription feed/QR generator. |
| `packages/oru-astro` | Optional NPM package (`@oru/astro`) providing an Astro integration (auto-configuring relative asset paths and emitting `oru.config.json` hints) plus accessible MDX components (`<Quiz>`, `<Spoiler>`, `<CodeBlock>`, `<Math>`, `<WikiLink>`, `<MediaCard>`) and `window.oru` -> `localStorage` fallback helpers (MIT/0BSD licensed so bundled book output has zero license friction). |
| `templates/` | Ready-to-use bilingual (`fa` RTL + `en` LTR) starter templates: `course` (interactive lessons + quizzes), `novel` (serialized chapters + typography + feed preset), and `wiki` (interlinked knowledge base + hover previews). |

---

## 3. Importing Arbitrary Astro Projects

Creators do **not** have to start from an Oru template. When pointed at any existing Astro repository, `oru-maker-core`:

1. **Detects Toolchain & Output Mode:** Inspects `package.json` (`npm` / `pnpm` / `bun` / `yarn`) and `astro.config.*`. Verifies static output (`output: 'static'`) and checks whether asset URLs resolve relatively (`build.format` / relative base). If root-absolute `/_astro/...` references are found in built HTML/CSS, the post-build rewriter normalizes internal links to relative paths cleanly without mutating the author's source files.
2. **Discovers Locales & Entry Routes:** Detects single-locale (`index.html`) or multi-locale (`fa/index.html`, `en/index.html`) trees, extracts `<html lang="..." dir="...">` and heading hierarchies to draft `manifest.locales` and `manifest.toc` automatically when an explicit `oru.manifest.json` is not yet present.
3. **Indexes Offline Search:** Runs Pagefind (or lightweight built-in static JSON indexing when Pagefind is disabled) against compiled `dist/` HTML, respecting `lang` and Persian/Arabic tokenization.
4. **Audits Fonts, Media & External Origins:**
   - Confirms every local image, font, stylesheet, script, and internal link resolves inside `site/`.
   - Lists every external `https://` URL (e.g., `https://www.youtube-nocookie.com/embed/...` or Google/CDN font URLs). Unapproved external origins trigger an actionable warning; approved origins are written to `manifest.permissions.network`.

---

## 4. Deterministic Smart-ZIP Packaging & Single-HTML Export

### 4.1 Canonical `.oru` Packager
- Writes `manifest.json` as entry `#0`, followed by `cover.*` (if present) and sorted `site/**` entries.
- Sets fixed modification timestamp (`1980-01-01T00:00:00Z`), UNIX permissions `0644`, and strips OS-specific extra ZIP headers so builds on Linux, macOS, and Windows produce identical `SHA-256` digests.
- Selects compression per extension/MIME:
  - `Deflate` (level 6–9) for HTML, CSS, JS, JSON, SVG, VTT, WASM.
  - `STORE` (level 0, raw contiguous bytes) for WOFF2/TTF/OTF fonts, WebP/AVIF/PNG/JPEG/GIF images, and MP4/WebM/Opus/MP3 media—guaranteeing zero-extract `HTTP 206` streaming in **Oru Viewer**.

### 4.2 Optional `--single-html` Bundler
- When invoked with `oru-maker pack --single-html`, inlines `<link rel="stylesheet">`, `<script>`, SVG/raster images, and subset `.woff2` fonts for a selected entry page into a single self-contained `.html` file.
- Emits a clear size warning if heavy video/audio assets exceed recommended single-HTML thresholds (e.g., `> 15 MiB`), guiding the creator toward the `.oru` container or external stream embeds.

---

## 5. Static Subscription Feed Publisher (`oru-feed.json`)

`oru-maker feed update` makes serialized publishing effortless:
1. Computes exact `size_bytes` and `sha256` of the newly built `.oru` file.
2. Creates or updates `oru-feed.json`, inserting or upgrading the matching `manifest.id` entry with its new `edition`, `published_at`, `changelog`, and `download_url`.
3. Optionally emits an `oru://subscribe?url=...` deep link and SVG/PNG QR code that authors can paste directly into their website, GitHub README, or announcement channel.
