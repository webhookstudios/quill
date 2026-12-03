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
  <a href="#why-quill">Why Quill</a> ·
  <a href="#what-works-today">Capabilities</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#for-agents-cli-and-mcp">For agents</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#license-and-credits">License and credits</a>
</p>

## The Sedge interface

Quill uses the **Sedge** workspace — a calm, typography-led interface built around the page:

- **Start screen.** Pick up recent documents, open a file, start from templates, or adjust preferences from the opening view.
- **Quiet single-row top bar.** Keeps essential document actions, search, export, and layout/review controls out of the page's way.
- **Collapsible right side panel.** Houses the **Inspector**, **Review**, **Library**, and **Assistant** tools, folded away until you need them.
- **Light and dark themes.** Full dark and light interface and paper options, plus configurable UI sizing and system-language support.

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
