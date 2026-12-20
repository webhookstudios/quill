<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/io.github.webhookstudios.Quill.png" width="128" height="128" alt="Quill icon: a dark teal tile with a cream feather quill">
</p>

<h1 align="center">Quill</h1>

<p align="center">
  <b>Write letters, reports, handbooks and anything with pages. A focused word processor built in Rust by Webhook Studios.</b>
</p>

<p align="center">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-1D665D?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs on macOS, Windows, Linux, BSD and the web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20BSD%20%C2%B7%20Web-247268?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1D665D?style=flat-square">
  <img alt="Agent-drivable over MCP" src="https://img.shields.io/badge/agents-MCP%20%C2%B7%20CLI-247268?style=flat-square">
</p>

<p align="center">
  <a href="#the-sedge-interface">Interface</a> ·
  <a href="#what-quill-adds">What Quill adds</a> ·
  <a href="#why-quill">Why Quill</a> ·
  <a href="#what-works-today">Capabilities</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#for-agents-cli-and-mcp">For agents</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#license-and-credits">License and credits</a>
</p>

<p align="center">
  <img src="docs/images/editor.png" width="860" alt="Quill editing a handbook: the title bar, the one-row format bar, the icon rail on the left and the page with its ruler">
</p>

## The Sedge interface

Quill uses **Sedge**, the shared look of the Webhook Studios apps, built around the page:

- **Title bar.** Undo and Redo, the document's name with its save state, Find, Comments, Export and the main menu.
- **Format bar.** One row for the paragraph style, font, size, bold, italic, colors, alignment, lists and indents, links, tables, pictures and comments.
- **Icon rail and side panels.** Assistant, Templates, Format, Blocks, Styles, Insert, Design, Decorative text, References, Book layout, Draw, Review, Mailings, View and Accessibility each open a panel of cards, rows and switches beside the page. A table, picture, shape, chart, diagram, equation or header adds its own panel while it is selected. The page keeps the whole window until you open one.
- **Start screen.** Recent documents, templates and quick actions, in the same look as the other Webhook Studios apps.
- **Twelve themes**, each light and dark, previewed as you hover them, and shared with the other Webhook Studios apps if you like.

<p align="center">
  <img src="docs/images/design-panel.png" width="860" alt="The Design panel beside the page, with whole-document looks shown as cards with their fonts and colors">
</p>

## What Quill adds

Quill started from WordCraft's document engine (its layout, file formats and commands) and is its own app on top. What you see and touch is new:

- **A new interface.** The Sedge title bar, format bar and side panels replace the ribbon; every old ribbon tab lives on as a panel.
- **Assistant.** Ask about the open document or have it make changes, with your own Claude key, another service or a model on your own computer. Every change is shown first and undoes in one step.
- **Design panel.** Whole-document looks with heading and body fonts and color palettes, plus your own.
- **Blocks.** Ready-made sections with live previews: click to add one at the cursor, or drag it onto the page.
- **Styles you can see.** Each quick style is shown in its own font, size and color.
- **Book layout.** One panel sets a manuscript up for print the way self-published books are usually sent in: trim size, mirrored margins, chapters that open on a right-hand page, running heads and page numbers.
- **Decorative text.** Sixteen headline looks, with the cursor following curved and arched text as you edit.
- **Your templates.** Add several at once, turn documents into templates, give each an icon, and remove the ones you no longer use.
- **Charts from your spreadsheets.** Pick cells from a workbook to fill a chart.
- **Setup and Help.** A short welcome on first run, and searchable guides on the rail.
- **Shared themes.** Pick a theme in Quill and every Webhook Studios app that follows it changes too.
- **Its own icons, app icon and installers** for Windows, Mac and Linux.

## Why Quill

- **Your files.** Opens and saves `.docx` (OOXML), `.odt`, `.rtf`, `.html`, `.md`, `.tex` (LaTeX), `.txt`, and `.json`; opens legacy 97–2003 `.doc`; exports selectable PDFs and page PNGs.
- **Fast.** Paragraph layout is cached, so edits in long documents re-lay out incrementally and pages rasterize on demand.
- **Everywhere.** One Rust codebase for macOS, Windows, Linux, BSD, and the web (WebAssembly via `eframe` on WebGPU/WebGL2).
- **Built for agents.** Every action is a command with a stable ID. The same command registry drives the UI, keyboard shortcuts, command search, `quill-cli`, the JSON control channel, and the MCP server.
- **Private.** Editing, layout, PDF export, and installed spelling/hyphenation packs run offline.
- **Open.** Dual-licensed under MIT or Apache-2.0.

## What works today

| Area | Highlights |
|---|---|
| **Writing** | Fast typing with IME, smart quotes, AutoCorrect, list autoformat (`* `, `1. `), dashes; word, sentence, and paragraph selection; clipboard with formatting; undo/redo; regex find and replace |
| **Formatting** | Fonts, sizes, bold/italic/underline styles, strike, sub/superscript, caps, highlight, colours, character spacing, Format Painter, Change Case, Clear Formatting |
| **Paragraphs** | Alignment, indents (draggable on the ruler), spacing, line spacing, tabs with leaders, borders, shading, keep with next, widow/orphan control |
| **Styles** | Built-in style set, Styles gallery and panel, create/modify/update styles, style sets, document themes |
| **Lists** | Bullets, numbering, multilevel lists, restart/set numbering value, custom formats |
| **Tables** | Insert by grid, merge/split, table styles with banded rows, borders, shading, repeating header rows, split-across-pages control, sort, formulas, text ↔ table |
| **Pages** | Margins, orientation, size, columns, page/column/section breaks, headers and footers (first page, odd/even), page numbers, watermarks, page borders, line numbers, vertical alignment, drop caps, hyphenation |
| **Objects** | Pictures (resize, crop, recolour, brightness/contrast, transparency, background removal, styles, rotation), shapes, text boxes, floating placement with wrapping (square, top & bottom, behind/in front) |
| **References** | Table of contents, footnotes and endnotes, citations and bibliography (APA, MLA, Chicago, IEEE), captions, table of figures, cross-references, index, table of authorities |
| **Review** | Spelling, suggestions, and hyphenation across 75 downloadable language packs, thesaurus, word count, comment cards/balloons, Track Changes, accept/reject, document comparison, editing restrictions, accessibility checker, document inspector |
| **Mailings** | Mail merge from CSV/TSV/spreadsheets, merge fields, address blocks, greeting lines, rules, previews, envelopes and labels |
| **Files** | `.docx` read/write, legacy 97–2003 `.doc` import, PDF export, `.odt`, `.rtf`, `.html`, `.md`, `.tex`, `.txt`, and `.json` import/export, PNG rendering |

See [ROADMAP.md](ROADMAP.md), [`docs/target-app-parity.md`](docs/target-app-parity.md), and [`docs/parity-checklist.md`](docs/parity-checklist.md) for current parity tracking.

## Quick start

```sh
git clone https://github.com/webhookstudios/quill.git
cd quill
cargo run --release -p quill -- --sample          # launch Quill with the sample document
cargo run --release -p quill -- report.docx       # open a document
```

Optional interface translations and embedded language data come from [webhookstudios/craft-i18n](https://github.com/webhookstudios/craft-i18n) pinned in `craft-i18n.rev`:

```sh
git clone https://github.com/webhookstudios/craft-i18n ../craft-i18n
git -C ../craft-i18n checkout "$(cat craft-i18n.rev)"
CRAFT_I18N_DIR="$PWD/../craft-i18n" cargo run --release -p quill -- --sample
```

Command-line interface (`quill-cli`):

```sh
quill-cli convert report.docx report.pdf          # docx, pdf, odt, rtf, html, md, tex, txt, png
quill-cli convert report.docx report.pdf --strict # exit 3 if glyphs or pictures would be omitted
quill-cli text report.docx                        # plain text extraction
quill-cli inspect report.docx                     # document structure as JSON
quill-cli run --template sample \
  --cmd 'select.text={"text":"Membership"}' --cmd format.bold --save out.docx
quill-cli run --script job.json                   # batch scripted edits and exports
```

Web build:

```sh
cd apps/quill-web && trunk serve                  # open http://127.0.0.1:8771/?sample
```

## For agents: CLI and MCP

Quill exposes its document engine over [Model Context Protocol](https://modelcontextprotocol.io) stdio (`quill://document` and `quill://commands` resources, plus editing, inspection, rendering, and optional UI control tools):

```sh
claude mcp add quill -- quill-cli mcp                                 # headless mode
# Confine filesystem access:
# quill-cli mcp --automation-read-root DIR --automation-write-root DIR

quill --control 7981 &                                                # drive a running desktop window
claude mcp add quill-app -- quill-cli mcp --connect 127.0.0.1:7981
```

See [`docs/mcp.md`](docs/mcp.md) and [`docs/control-protocol.md`](docs/control-protocol.md) for details.

## Architecture

| Layer | Crates / Apps | Role |
|---|---|---|
| L0 | `quill-control-key`, `quill-geom` | Control-port key files, units, rectangles, and measurement parsing |
| L1 | `quill-doc`, `quill-fonts`, `quill-proof` (`craft-proof`) | Document model and editing primitives, font DB and shaping, proofing |
| L2 | `quill-docbin`, `quill-docx`, `quill-formats`, `quill-layout` | `.doc` reader, OOXML `.docx`, ODT/RTF/HTML/Markdown/LaTeX/TXT, line/page/table layout |
| L3 | `quill-pdf`, `quill-render` | Krilla PDF writer and `vello_cpu` page rasterizer |
| L4 | `quill-engine` | `Session`, undo snapshots, command registry, I/O dispatch |
| L5 | `quill-mcp`, `quill-zotero` | MCP server and Zotero integration protocol |
| L6 | `quill-ui-egui` | Sedge UI, canvas, rulers, inspectors, i18n, and themes |
| Apps | `quill`, `quill-cli`, `quill-web` | Desktop app (`apps/quill`), CLI (`apps/quill-cli`), browser WASM app (`apps/quill-web`) |

Developer and contributor rules live in [AGENTS.md](AGENTS.md) and [`docs/architecture.md`](docs/architecture.md). Run the workspace checks with `cargo xtask ci` (or `cargo xtask layers` / `cargo xtask assets`).

## Downloads

Tagged releases on [GitHub Releases](https://github.com/webhookstudios/quill/releases) publish desktop and web packages along with `SHA256SUMS.txt`:

- **Linux:** `quill-<ver>-linux-x86_64.AppImage` (+ `.zsync`), `.deb`, `.rpm`, `.tar.gz`
- **macOS:** `quill-<ver>-macos-universal.dmg`, `quill-cli-<ver>-macos-universal.zip`
- **Windows:** `quill-<ver>-windows-x64.msi`, `quill-<ver>-windows-x64-portable.zip`
- **Web:** `quill-web-<ver>.zip`

## License and credits

Quill is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 Webhook Studios.

Quill is built on upstream **WordCraft** by the ArtCraft Team and the WordCraft contributors. Required notices and third-party license attributions are kept in [NOTICE](NOTICE) and [ATTRIBUTION.md](ATTRIBUTION.md).
