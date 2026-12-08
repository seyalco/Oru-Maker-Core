---
name: oru-template-and-rtl-authoring
description: >-
  Create or update @oru/astro interactive components and bilingual starter
  templates (course, novel, wiki) with native dark/light themes, Persian/Arabic
  RTL + LTR typography, embedded default fonts, and graceful window.oru state
  fallback. Use when working on packages/oru-astro or templates/.
---

# `@oru/astro` Components, Templates & Multilingual RTL Authoring

Read [../../docs/format-spec.md](../../docs/format-spec.md) (Sections 2 & 3) and [../../docs/foundation/001-standard-astro-not-custom-dsl.md](../../docs/foundation/001-standard-astro-not-custom-dsl.md) first.

## Implementation Procedure

1. **Zero-Lock-In Standard Astro:**
   - Every starter template (`course`, `novel`, `wiki`) must run cleanly under plain `astro dev` and `astro build` in any browser without requiring `Oru-Viewer`.
   - Keep `packages/oru-astro` and `templates/` under the repository's permissive `Apache-2.0` license so creators and platform integrators face zero copyleft constraints on their published books or custom embeds.
2. **Graceful `window.oru` Capability Bridge:**
   - Route interactive component persistence (`<Quiz>`, chapter-unlock gates, flashcard state) through a single typed client wrapper that uses `window.oru.getState` / `setState` when running inside `Oru-Viewer` and transparently falls back to `localStorage` namespaced by `oru:<book-id>:<key>` in regular browsers.
   - Synchronize native dark/light theme toggles with both `prefers-color-scheme` and `window.oru.getTheme()` / `onThemeChange` so creator themes work standalone and inside the Viewer.
3. **First-Class Persian/Arabic RTL & Embedded Default Fonts:**
   - Set explicit `<html lang="..." dir="rtl"|"ltr">` on every locale route and declare matching entries in `manifest.locales`.
   - Use CSS logical properties (`margin-inline`, `padding-inline`, `border-inline-start`, `inset-inline-end`) exclusively—never hardcode physical `left`/`right` in layout components.
   - Bundle clean subset `.woff2` default fonts (`Vazirmatn` for Persian/Arabic, `Inter` / `Literata` for Latin, `JetBrains Mono` for code) wired to `--oru-font-sans`, `--oru-font-serif`, and `--oru-font-mono` so books render crisply offline while still allowing creators to swap in custom fonts or external font links.
   - Preserve Zero-Width Non-Joiner (`U+200C` ZWNJ / نیم‌فاصله) across MDX processing, copy-to-clipboard buttons, KaTeX math wrappers, and Pagefind search indexing, and isolate inline LTR code/identifiers inside RTL prose with `<bdi>` or `dir="ltr"`.

## Verification Checklist

- Run `astro build` and `oru-maker check` on every starter template (`course`, `novel`, `wiki`) with zero warnings.
- Test interactive `<Quiz>`, `<Spoiler>`, `<CodeBlock>`, `<Math>`, and `<WikiLink>` components in both `fa` (`rtl`) and `en` (`ltr`), in both dark and light themes, and verify state persistence with and without `window.oru` mocked.
