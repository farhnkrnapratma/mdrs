# Accessibility

mdrs aims to be usable by everyone, including people who use a keyboard only, screen readers, screen magnifiers, voice control or other assistive technology. This document states what we aim for, what we ask of contributors, and how to report a barrier.

This statement covers two things: the HTML the mdrs engine produces from MDRS, which every page rendered with mdrs inherits, and the documentation site at [mdrs.fkp.my.id](https://mdrs.fkp.my.id) (`website/`). The CLI, language server, MCP server and editor extensions have no user interface of their own; they run inside a terminal or an editor and follow its accessibility.

## Goals

We aim to meet the [Web Content Accessibility Guidelines (WCAG) 2.2](https://www.w3.org/TR/WCAG22/) at level AA. This is a goal, not a claim of conformance. Our priorities are:

- **Keyboard:** every action works with the keyboard alone, with a visible and logical focus order.
- **Screen readers:** content uses semantic HTML and landmarks; controls have accessible names, roles and states.
- **Readable content:** sufficient contrast, text that reflows at 400% zoom, and color never the only signal.
- **Motion:** animation respects `prefers-reduced-motion`.
- **Language:** each page declares its language, including translated pages.

For the HTML the engine produces:

- **Semantic output:** headings keep their level and get stable `id`s for links and the table of contents; lists, tables, block quotes, footnotes and code are real HTML elements.
- **Tabs:** `:::tabs` and `:::snippets` produce a `tablist` of `tab` buttons with `aria-selected`, and a `tabpanel` for each tab.
- **Text alternatives:** images take their alt text from `![alt](src)`; task-list states have screen-reader text next to their icon; decorative icons are `aria-hidden`.
- **Footnotes:** references are described by a labeled "Footnotes" section, and every back link has an accessible name.
- **Math:** KaTeX output includes MathML for screen readers.
- **Diagrams:** Mermaid diagrams are drawn as inline SVG; `accTitle` and `accDescr` in the source become the diagram's `<title>` and `<desc>`.
- **Sanitizer:** sanitizing keeps the ARIA attributes and roles the engine emits.

For the documentation site: a skip link, labeled landmarks, `aria-current` on the current page, permanent links on headings with an accessible name, and an accessibility menu for reduced motion, high-contrast text, a stronger focus ring, a dyslexic-friendly font and larger text.

## Contributor expectations

Changes that affect the user interface must:

- pass the axe check: the `website-e2e` CI job runs [axe](https://github.com/dequelabs/axe-core) with the WCAG 2.2 AA rules on the home page, the playground and every docs page, at desktop and phone width, and fails on any console error. It runs only when `website/` changes, and the site uses the published npm packages, so a change to the engine's HTML output is not covered by it: run axe locally on a page that renders the changed output;
- be tried once with the keyboard alone;
- be spot-checked with a screen reader when they add or change interactive elements;
- follow the accessibility checklist in the pull request template.

Content changes use real headings in order, real lists, descriptive link text, text alternatives for images, and captions or transcripts for audio and video.

## Reporting a barrier

Open an issue with the [accessibility template](../../issues/new?template=accessibility.yml), or email [contact@fkp.my.id](mailto:contact@fkp.my.id) if you prefer not to use GitHub. Tell us what you were trying to do, where, what happened, and which browser and assistive technology you used. You never need to share personal or medical information.

### Severity

| Severity | Meaning |
|---|---|
| Critical | A task cannot be completed at all. |
| Serious | A task can be completed only with great difficulty. |
| Moderate | A task is frustrating but can be completed. |
| Minor | An inconvenience. |

### How we respond

mdrs is maintained by one person, so responses are best-effort. We aim to acknowledge a report within a week, to work on Critical and Serious barriers before other work, and to offer a workaround when we can. We ask the reporter to confirm a fix before closing the issue when possible.

## Supported environments

The automated check runs in Chromium, at a desktop size and with Pixel 7 phone emulation. We aim to support the current versions of Firefox, Chrome, Edge and Safari on desktop, Safari on iOS and Chrome on Android, with common screen readers such as NVDA, JAWS, VoiceOver and TalkBack. We have not tested every combination, so please report any barrier you find.

## Known limitations

- **Tabs:** tabs from `:::tabs` and `:::snippets` do not link each tab to its panel (`aria-controls`, `aria-labelledby`) and do not move between tabs with the arrow keys; each tab is a separate button in the Tab order.
- **Charts:** a `chart` block is drawn in the browser as SVG and has no text alternative; its values appear only in a pointer tooltip. Give the key numbers in the surrounding text or in a table.
- **Diagrams:** a Mermaid diagram without `accTitle` has no accessible name, and screen readers may read its labels as loose text. Add `accTitle` and `accDescr` to every diagram.
- **Engine output in CI:** the automated axe check covers the documentation site only, not every construct the engine can produce.

## Ownership

The maintainer, Farhan Kurnia Pratama, is responsible for accessibility triage and for keeping this document current. Suggestions for this document are welcome as an issue or pull request.
