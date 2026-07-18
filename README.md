# Guitar Book

A lightweight Tauri 2 desktop app for macOS and Windows that finds guitar and
piano sheets, then keeps downloads organized in a local library.

Built with React, TypeScript, and Rust.

## Download

Installers are published on the
[GitHub Releases](https://github.com/yyeatgrass/guitar-book/releases) page.

| Platform | File |
| --- | --- |
| macOS (Apple Silicon) | `Guitar.Book_*_aarch64.dmg` |
| Windows | `Guitar.Book_*-setup.exe` or `Guitar.Book_*_en-US.msi` |

Intel Mac users can build locally with `./scripts/build-macos.sh`, which produces
`Guitar Book_*_x64.dmg` on an Intel machine.

GitHub Actions builds both platforms on every push to `main` and on version
tags (`v*`). Tag a release (for example `v2.0.0`) to publish downloadable
assets automatically.

## Features

- Typo-tolerant song-name and optional artist search
- Guitar or piano sheet selection
- Multiple sheet catalogs: 简谱之家, 吉他派, Chordie, Ultimate Guitar, Songsterr, Wikimedia Commons
- Broader Chinese/international web discovery via Baidu, Sogou, 360, Google, Yahoo, and Bing
- Result lists are mixed across sources so one site cannot fill the whole page
- Only actual matching pages are displayed; empty sources add no placeholders
- View Source opens the original website
- Download appears for direct PDF/image/MusicXML/Guitar Pro files
- Every download gets a separate source-labelled song subfolder
- Configurable local library directory
- Expandable multi-page song folders with Open and Finder actions

The app does not bypass logins, paywalls, DRM, or other access controls. Check
each source's copyright, purchase, and access terms.

## Install the app

### macOS

1. Download the latest `Guitar Book_*.dmg` from
   [Releases](https://github.com/yyeatgrass/guitar-book/releases).
2. Open the disk image and drag **Guitar Book** into Applications.
3. Open the app from Applications (or Spotlight).

The release build is unsigned. If macOS blocks it, Control-click the app,
choose **Open**, then confirm **Open**.

### Windows

1. Download the `.exe` or `.msi` installer from
   [Releases](https://github.com/yyeatgrass/guitar-book/releases).
2. Run the installer and follow the prompts.
3. If the window opens blank, install the Microsoft WebView2 Runtime.

## User guide

### 1. Choose where downloads are saved

The default library is `Downloads/Guitar Book`. To use another location:

1. Click **Choose Library Folder…**.
2. Select or create a folder.
3. Confirm the selection. Future downloads will be saved there.

Click **Open Folder** at any time to open this directory in Finder or File
Explorer.

### 2. Search for a sheet

1. Enter the song title in **Song name**.
2. Optionally enter the performer or composer in **Artist**. This is useful for
   songs with common names.
3. Select **Guitar** or **Piano** under **Sheet type**.
4. Click **Search Sheets** or press Enter.

Search accepts Chinese and English titles and tolerates small spelling errors.
Every query is checked across multiple catalogs and web engines, including
简谱之家, 吉他派, Chordie, Ultimate Guitar, Songsterr, Wikimedia Commons, Google,
Baidu, Sogou, 360, Yahoo, and Bing. Choose Guitar or Piano before searching.

While searching, the status line may show that web sources are being checked.
Some engines return fewer results when they present a captcha or require
JavaScript. If no results appear, try the official title, remove punctuation,
or add the artist.

### 3. Use a search result

- **View Source** opens the original web page. Use this for every result to
  review the sheet and the source's access terms.
- **Download** appears only when the source exposes supported sheet files that
  the app can save directly (or when 简谱之家 provides extractable images).
- Interactive sites such as Chordie, Ultimate Guitar, and Songsterr are usually
  **View Source** only.
- A completed download changes to **Downloaded** and is added to **My Library**.
- **Google Images** and **Baidu Images / 百度图片** open a broader image search
  for the current song and instrument in your browser. Review the source page
  and its usage rights before saving an image manually.

Each download receives a separate source-labelled folder, for example
`Wonderful Tonight — Chordie`. Downloading another result with the same name
creates `Wonderful Tonight — Chordie (2)` instead of mixing its pages with the
first download.

### 4. Manage My Library

1. Click **Show My Library**.
2. Use **Search your library** to filter downloaded folders.
3. Click the arrow or song title to show all pages.
4. Click **Open** beside a page to view it.
5. Click **Open Folder** to reveal all files for that download.
6. Click **Delete** to remove the complete download folder and its files.

Use **Search Results** to return to the current result list without searching
again. Click **Refresh** if files were added, moved, or removed outside the app.

### Supported downloaded files

- PDF
- MusicXML (`.musicxml`, `.xml`, `.mxl`)
- Guitar Pro (`.gp`, `.gp3`, `.gp4`, `.gp5`, `.gpx`)
- Images (`.png`, `.jpg`, `.jpeg`, `.webp`)

Some websites provide an interactive viewer rather than downloadable files. In
that case, use **View Source**; the app will not bypass logins, paywalls, or DRM.

## Development requirements

- Node.js 22+
- Rust stable
- macOS: Xcode Command Line Tools
- Windows: Microsoft C++ Build Tools and WebView2

## Development

```sh
npm install
npm run tauri dev
```

Run the full sanity suite before committing a change:

```sh
npm run sanity
```

It builds and tests the frontend, checks Rust formatting, runs Rust tests, and
treats Rust lints as errors. To enable it automatically for commits:

```sh
git config core.hooksPath .githooks
```

The optional live-source check is `npm run sanity:live`.

## Build macOS

```sh
chmod +x scripts/build-macos.sh
./scripts/build-macos.sh
```

The `.app` and `.dmg` are written under
`src-tauri/target/release/bundle/`. Unsigned local builds may require
Control-clicking the app and choosing Open.

## Build Windows

Run in PowerShell on Windows:

```powershell
.\scripts\build-windows.ps1
```

NSIS `.exe` and MSI installers are written under
`src-tauri\target\release\bundle\`.

## Release checklist

1. Bump `version` in `package.json` and `src-tauri/tauri.conf.json`.
2. Update this README if install steps or UI labels changed.
3. Commit, push `main`, then tag and push:

   ```sh
   git tag v2.0.0
   git push origin v2.0.0
   ```

4. Wait for the **Build desktop apps** workflow to finish.
5. Confirm the GitHub Release has macOS and Windows installers attached.

Existing sheets in per-song folders remain available after migrating from the
previous macOS app.
