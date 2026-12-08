# Oru Maker Roadmap

This roadmap tracks engineering milestones from foundation design through the CLI, `@oru/astro` starter templates, interactive TUI, cross-platform GUI Studio, and automated release pipelines.

---

## M0 — Foundation & Shared Format Contract (Completed)

- [x] Establish project story (`docs/story.md`), one-core / three-adapter architecture (`docs/architecture.md`), and GPL-3.0-or-later licensing.
- [x] Record foundational Architectural Decision Records (`docs/foundation/001`–`005`).
- [x] Define canonical `.oru` v1 container, `manifest.json`, `window.oru` bridge, `--single-html`, and `oru-feed.json` specs (`docs/format-spec.md`) synchronized with **[Oru-Viewer](https://github.com/seyalco/Oru-Viewer)**.
- [x] Publish contributor & AI agent rules (`AGENTS.md`) and operational skills (`skills/`).

---

## M1 — Core Engine & Scriptable CLI (`oru-maker`)

- [ ] Scaffold Cargo workspace (`crates/oru-format`, `crates/oru-maker-core`, `crates/oru-maker-cli`).
- [ ] Implement Astro project inspector & build runner (detecting package manager, verifying static build output, normalizing relative asset paths inside compiled output without mutating author source).
- [ ] Implement offline auditor: broken internal link checks, font/media inventory, and external network origin extraction (`manifest.permissions.network`).
- [ ] Implement deterministic `.oru` ZIP packager (`Deflate` for markup/code, `STORE` for binary media/fonts, normalized timestamps, reproducible `SHA-256`) plus `inspect` and `unpack` commands.
- [ ] Implement `--single-html` standalone bundler for single-page handouts and `--json` output across all CLI subcommands.

---

## M2 — `@oru/astro` Kit, Starter Templates & Feed Publisher

- [ ] Build `packages/oru-astro` (permissively licensed MIT/0BSD runtime helpers so creator books have zero licensing friction):
  - `window.oru` v1 typed client with automatic `localStorage` fallback in standard browsers.
  - Interactive MDX components: `<Quiz>` (with optional chapter-unlock gating), `<Spoiler>`, `<CodeBlock>` (one-click copy), `<Math>` (KaTeX SVG + copy LaTeX source), `<WikiLink>` (hover/tap preview card), and `<MediaCard>` (audio/video timestamps + external embed wrapper).
- [ ] Ship three bilingual (`fa` Persian RTL + `en` English LTR) starter templates (`oru-maker init --template course|novel|wiki`) with embedded `Vazirmatn` + `Inter` default typography and native dark/light themes.
- [ ] Implement `oru-maker feed` (`init`, `update`, `verify`, QR code & `oru://subscribe` link generator) producing valid `oru-feed.json` manifests.
- [ ] Build the reference *Welcome to Oru* showcase `.oru` book used for end-to-end integration tests with `Oru-Viewer`.

---

## M3 — Interactive Terminal UI (`oru-maker tui`)

- [ ] Build `crates/oru-maker-tui` (`ratatui` + `crossterm`) layered thinly over `oru-maker-core`.
- [ ] Interactive project import wizard, live build log & diagnostic navigator, network permission review toggle, edition version bumper, and one-key `.oru` + `oru-feed.json` export.

---

## M4 — Cross-Platform Visual Studio (`Oru Maker Studio` GUI)

- [ ] Build `apps/maker-gui` (**Tauri v2** desktop app for Linux, Windows, and macOS) sharing `oru-maker-core` directly in Rust.
- [ ] Visual Astro folder importer & template launcher, form-based `manifest.json` / cover / locale / TOC editor, embedded live preview with `window.oru` state simulator (light/dark toggle, reset state, mobile/desktop viewport switcher), and one-click `.oru` / `.html` / `oru-feed.json` export.

---

## M5 — CI/CD, Author GitHub Action & Cross-Platform Releases

- [ ] Automated CI testing deterministic `.oru` `SHA-256` reproducibility across Linux, macOS, and Windows runners.
- [ ] Reusable GitHub Action (`seyalco/Oru-Maker/action`) allowing authors to push Markdown/Astro commits to GitHub and automatically publish updated `.oru` releases + `oru-feed.json` to GitHub Pages or S3/R2.
- [ ] Packaged binary & desktop GUI releases (`.deb`, `.rpm`, `.AppImage`, `.msi`/`.exe`, `.dmg`, Homebrew/Cargo install) with `SHA-256` checksums.
