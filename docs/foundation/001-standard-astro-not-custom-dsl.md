# 001 — Standard Astro Projects as the Authoring Source (Not a Custom DSL)

- **Status:** Accepted
- **Date:** 2026-12-08

## Decision

Oru Maker imports, scaffolds, and packages **standard Astro static site projects** rather than inventing a proprietary document markup language or attempting to clone general-purpose vector/page-layout suites (such as Inkscape or InDesign).

## Why

- Astro + MDX already provides an approachable writing format for educators and novelists while unlocking unrestricted HTML, CSS, SVG, animations, YouTube/media embeds, KaTeX math, and native dark/light themes for template designers.
- Every modern AI coding assistant speaks Astro, TypeScript, MDX, and CSS fluently, enabling authors to customize book layouts and interactive widgets rapidly without learning an obscure syntax.
- Keeping source projects 100% compatible with `astro dev` and `astro build` guarantees zero vendor lock-in: even without Oru Maker, an author's manuscript compiles to a working website forever.

## Rejected Alternatives

- **Custom typesetting/animation DSL:** Steep learning curve, tiny ecosystem, and constant reinvention of layout and media primitives the web already standardizes.
- **Full vector/canvas desktop editor:** Duplicates mature specialized tools (Inkscape, GIMP, Krita) while bloating the packager and producing fragile fixed-coordinate layouts.

## Consequences

- Oru Maker focuses cleanly on importing Astro projects, auditing offline integrity, providing high-craft starter templates (`@oru/astro`), packaging `.oru` / `.html` outputs, and publishing subscription feeds.
