# Oru Maker Core

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg?style=flat-square)](LICENSE)
[![Format: .oru v1](https://img.shields.io/badge/Format-.oru%20v1-0ea5e9?style=flat-square)](docs/format-spec.md)
[![Desktop Studio: Oru Studio](https://img.shields.io/badge/Studio-Oru--Studio-10b981?style=flat-square)](https://github.com/seyalco/Oru-Studio)
[![Viewer Core: Oru Viewer Core](https://img.shields.io/badge/Viewer_Core-Oru--Viewer--Core-6366f1?style=flat-square)](https://github.com/seyalco/Oru-Viewer-Core)

> **Headless Rust core library, CLI (`--json`), TUI (`ratatui`), and `@oru/astro` kit that turn Astro projects into stream-ready `.oru` interactive books, standalone `.html` exports, and static `oru-feed.json` subscription feeds.**

**Oru Maker Core** is the permissive, open-source (**Apache-2.0**) packaging engine and command-line/terminal toolchain for the **Oru (`.oru`)** interactive document ecosystem. It intentionally contains **no desktop GUI**—keeping the core library, CLI, and TUI razor-focused, fast, and easy to embed into CI pipelines, AI coding workflows, or dedicated visual authoring apps.

Companion repositories in the Oru ecosystem:
- **[Oru Studio](https://github.com/seyalco/Oru-Studio)** — Zero-friction standalone desktop authoring app & hackable base Astro book template for non-technical creators (powered by `Oru-Maker-Core`).
- **[Oru Viewer Core](https://github.com/seyalco/Oru-Viewer-Core)** — Reusable Rust viewer core & local streaming engine for reading `.oru` books (flagship end-user showcase: **[Oru Studio](https://github.com/seyalco/Oru-Studio)**).

---

## Why Oru Maker Exists

Authoring rich educational books and serialized publications has historically forced an unpleasant trade-off:

- **Word processors & PDF exporters** make simple text easy, but choke on interactive quizzes, spoilers, copyable code blocks, audio/video timestamps, dark/light themes, and mobile-friendly reflow.
- **Raw web frameworks** give unlimited creative power, but hand you a `dist/` folder full of hundreds of loose files that cannot be shared like a single PDF or subscribed to offline without hosting and maintaining a live website.

**Oru Maker bridges that final mile:**
1. Point Oru Maker at **any Astro project** (or scaffold one from ready-made Course, Serialized Novel, or Multilingual Wiki templates).
2. Oru Maker builds the project, generates an offline search index, audits relative asset paths, embedded fonts, and external embeds (such as YouTube videos), and synthesizes or validates `manifest.json`.
3. It outputs a deterministic, stream-optimized **`.oru` archive** for **[Oru Viewer](https://github.com/seyalco/Oru-Viewer)** (plus an optional `--single-html` standalone file for quick browser previews) and updates your static **`oru-feed.json`** subscription manifest in one step.

Read the full background in **[The Story & Philosophy Behind Oru Maker](docs/story.md)**.

---

## Core Capabilities

- **Headless Rust Core + CLI + TUI (`oru-maker-core`):**
  - **Rust Library (`crates/oru-maker-core` + `crates/oru-format`):** Embeddable packaging, Astro inspection, offline auditing, and feed publishing engine consumed directly by **[Oru Studio](https://github.com/seyalco/Oru-Studio)** and third-party tools.
  - **CLI (`oru-maker`):** Scriptable commands with `--json` output for CI/CD pipelines, GitHub Actions, and AI coding agents.
  - **TUI (`oru-maker tui`):** Fast, keyboard-driven terminal dashboard (`ratatui`) for importing Astro projects, inspecting asset/network audits, and building `.oru` releases.
- **Zero Lock-In Astro Workflow:** Your source of truth remains a 100% standard Astro repository (`astro.config.*`, MDX, CSS/Tailwind, islands). It always previews cleanly in any browser via `astro dev`.
- **Stream-Optimized, Deterministic `.oru` Packaging:** Compresses text/markup/SVG with `Deflate` while storing already-compressed media and fonts (`.woff2`, `.webp`, `.avif`, `.mp4`, `.opus`) with `STORE` (`0` compression) and normalized metadata—enabling instant zero-extract `HTTP 206` streaming in **Oru Viewer** and reproducible `SHA-256` hashes.
- **Optional Single-File HTML Export (`--single-html`):** Inline CSS, scripts, images, and subset fonts into a single `.html` file for lightweight handouts and instant browser sharing.
- **Offline & Network Permission Auditor:** Automatically detects broken internal links, absolute path pitfalls, unbundled local fonts, and external network origins—recording intentional embeds (like YouTube iframes or external font links) cleanly in `manifest.permissions.network`.
- **`@oru/astro` Companion Kit & Starter Templates:** Optional zero-lock-in Astro components (`<Quiz>`, `<Spoiler>`, `<CodeBlock>`, `<Math>`, `<WikiLink>`, `<MediaCard>`) wired to the `window.oru` state bridge (gracefully falling back to `localStorage` in normal browsers), with first-class **Persian/Arabic RTL + English LTR** multilingual templates and embedded default typography.
- **Serverless Subscription Publisher (`oru-feed.json`):** Generate and update static subscription feeds with verified `SHA-256` digests, semantic edition changelogs, and shareable subscription links/QR codes ready for GitHub Pages, GitHub Releases, Cloudflare R2/Pages, or S3.

---

## End-to-End Authoring Pipeline

```mermaid
flowchart LR
    A["Astro Project (Existing or Starter Template)"] --> B["Oru Maker Core (Import, Build & Pagefind Index)"]
    B --> C["Asset, Font & Network Permission Auditor"]
    C --> D["Deterministic Packager"]
    D -->|Primary distributable| E["book.oru (Deflate markup + STORE media)"]
    D -->|Optional lightweight handout| F["book.html (Single-file inline HTML)"]
    E --> G["Feed Publisher (SHA-256 + Changelog)"]
    G --> H["oru-feed.json (Static Host / GitHub / S3)"]
```

---

## Quick Start (v0.1)

### Prerequisites
- **Rust 1.85+** (Cargo)
- **Node.js 20+** (only needed when building Astro projects directly)

### 1. Build & Package the Bilingual Astro Showcase

```bash
# Build the included Persian RTL + English LTR interactive Astro showcase
cd examples/welcome-to-oru && npm install && npm run build && cd ../..

# Package into a deterministic .oru archive + optional standalone single-HTML handout
cargo run -p oru-maker-cli -- pack ./examples/welcome-to-oru \
  --skip-build \
  -o ./out/welcome-to-oru.oru \
  --single-html ./out/welcome-to-oru.html

# Inspect manifest, Deflate/STORE breakdown, and SHA-256
cargo run -p oru-maker-cli -- inspect ./out/welcome-to-oru.oru

# Publish or update a static serverless subscription feed (oru-feed.json)
cargo run -p oru-maker-cli -- feed update \
  --feed ./out/oru-feed.json \
  --download-url https://example.org/welcome-to-oru.oru \
  ./out/welcome-to-oru.oru

# Launch the interactive Terminal UI dashboard
cargo run -p oru-maker-cli -- tui ./examples/welcome-to-oru
```

### 2. Scaffold a Brand-New Interactive Book

```bash
cargo run -p oru-maker-cli -- init ./my-book --template course   # or: novel | wiki
```

---

## Repository Documentation Map

| Document | Purpose |
| :--- | :--- |
| **[docs/story.md](docs/story.md)** | Why Oru Maker builds on standard Astro instead of inventing a custom DSL or WYSIWYG monolith |
| **[docs/architecture.md](docs/architecture.md)** | One-core / three-adapter (`CLI`, `TUI`, `GUI`) architecture, build pipeline, and `@oru/astro` kit design |
| **[docs/format-spec.md](docs/format-spec.md)** | Canonical `.oru` v1 archive layout, `manifest.json` schema, `window.oru` API, `--single-html`, and `oru-feed.json` spec |
| **[docs/roadmap.md](docs/roadmap.md)** | Phased engineering, template kit, TUI/GUI, and CI/CD release milestones (`M0`–`M5`) |
| **[docs/foundation/](docs/foundation/README.md)** | Numbered Architectural Decision Records (ADRs) explaining **why** foundational choices were made |
| **[AGENTS.md](AGENTS.md)** | Contributor and AI coding agent rules, core/adapter boundaries, and packaging invariants |
| **[skills/](skills/)** | Workspace agent skills for Astro-to-`.oru` packaging, RTL/template authoring, and `oru-feed.json` publishing |

---

## License

Oru Maker, `oru-maker-core`, `@oru/astro`, and its starter templates are released under the permissive **[Apache License 2.0 (Apache-2.0)](LICENSE)**—enabling unrestricted embedding into third-party publishing pipelines, custom tools, and commercial or open-source workflows with explicit patent protection. Books and assets packaged with Oru Maker belong entirely to their creators.
