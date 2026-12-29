<p align="center">
  <a href="https://www.daust.org">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="site/brand/daust-logo-light.png">
      <img src="site/brand/daust-logo.png" alt="DAUST, Dakar American University of Science and Technology" width="320">
    </picture>
  </a>
</p>

<h1 align="center">Different</h1>

<p align="center">
  A free, open source PDF reader and editor, built by <a href="https://www.daust.org">DAUST</a>.<br>
  It works on your device: no account, no uploads, no AI features.
</p>

<p align="center">
  <img src="site/brand/app-home.webp" alt="Different's home screen: a card to open a PDF over tiles for its tools" width="860">
</p>

Different opens, edits, signs, redacts and recognises text in PDFs. It is written in Rust and comes as a desktop app for macOS, Windows and Linux, a browser app, iOS and Android apps, a command line tool, and a local MCP server for coding agents. They all share one engine.

## Features

| | |
|---|---|
| **Read** | Tabs, split view, outline, layers, search, bookmarks, dark pages, 3D and media annotations |
| **Edit** | Change text, images and tables inside the PDF, keeping the original fonts |
| **Mark up** | Highlights, notes, drawings, stamps, measurements |
| **Redact** | Removes the text, paths and pixels from the file, then checks nothing is left |
| **Recognise** | Makes scanned pages searchable, offline |
| **Forms and signatures** | Fill and create forms, sign with a drawing or a certificate, verify PAdES signatures |
| **Pages** | Merge, split, reorder, rotate, crop, number, compress, repair, encrypt, compare |
| **Export** | Markdown, plain text, Word, Excel, JSON, images |
| **Automate** | Every tool is also a command with JSON output, and an MCP tool |
| **Extend** | Local plugins with explicit permissions and no network access |

## Download

Get the app for macOS, Windows or Linux, or open it in the browser, at [different.utachi.website](https://different.utachi.website). It keeps itself up to date.

## Build and run

You need [rustup](https://rustup.rs); it installs the Rust version pinned in `rust-toolchain.toml`. On Linux, also install `libxkbcommon-dev`, and `libxkbcommon-x11-0` for X11.

```sh
git clone https://github.com/utachicodes/different.git
cd different
cargo build --release
```

Open the desktop app:

```sh
target/release/reader-desktop file.pdf
```

Set `READER_GPU=0` to draw on the CPU instead of the GPU.

With [Nix](https://nixos.org), `nix build` makes the app and the command line tool, and `nix run . -- file.pdf` opens the app.

## Command line

```sh
target/release/different info file.pdf --json
target/release/different edit-text invoice.pdf --page 1 --match "Net 30" --text "Net 15" -o new.pdf
target/release/different merge cover.pdf report.pdf:1-4 -o packet.pdf
target/release/different sign file.pdf --cert signer.p12 --password-stdin -o signed.pdf
```

`different --help` lists every command. `different mcp` starts the local MCP server.

## Website

The site is static HTML in [`site/`](site), styled with DAUST's design tokens: navy `#153b6a`, orange `#ed8425`, Saira for headings and Montserrat for text, in light and dark. Build it into `site/dist`:

```sh
bash site/build.sh
```

## Deployments

| Environment | Branch | What it does |
|---|---|---|
| production | `main` | The live site, [different.utachi.website](https://different.utachi.website) |
| dev | `dev` | The test site, [dev.different.utachi.website](https://dev.different.utachi.website) |
| release | `release` | Builds, signs and publishes the apps, which the site and installed copies then pick up |

## Repository

| Path | What it holds |
|---|---|
| `apps/` | Desktop and browser app, command line tool, iOS, Android, Windows setup |
| `crates/` | The engine: core, editing operations, OCR, export, signing, scanning, plugins |
| `site/` | The website |
| `packaging/` | Linux and Nix packaging |
| `scripts/` | Build, packaging and check scripts |

Before you contribute, read [AGENTS.md](AGENTS.md) for the project rules and [DESIGN.md](DESIGN.md) for the interface rules, then run `scripts/guardrails.sh`.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
