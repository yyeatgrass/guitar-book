# Guitar Book

A lightweight Tauri 2 desktop app for macOS and Windows that finds guitar and
piano sheets, then keeps downloads organized in a local library.

Built with React, TypeScript, and Rust.

中文说明见下方 [中文指南](#中文指南吉他书)。

## Download

Installers are published on the
[GitHub Releases](https://github.com/yyeatgrass/guitar-book/releases) page.

| Platform | File |
| --- | --- |
| macOS Apple Silicon (M1/M2/M3/M4) | `Guitar.Book_*_aarch64.dmg` |
| macOS Intel | `Guitar.Book_*_x64.dmg` |
| Windows | `Guitar.Book_*-setup.exe` or `Guitar.Book_*_en-US.msi` |

If macOS says the app is “not supported on this Mac”, you downloaded the wrong
CPU build — Intel Macs need `*_x64.dmg`, Apple Silicon needs `*_aarch64.dmg`.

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
- Downloads use a song → source folder hierarchy
- Configurable local library directory
- Expandable song folders with per-source subfolders and Open actions

The app does not bypass logins, paywalls, DRM, or other access controls. Check
each source's copyright, purchase, and access terms.

## Install the app

### macOS

1. Download the macOS `.dmg` that matches your Mac from
   [Releases](https://github.com/yyeatgrass/guitar-book/releases):
   Apple Silicon → `*_aarch64.dmg`, Intel → `*_x64.dmg`.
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

Downloads are organized as `Song / source / Sheet…`, for example:

```text
Guitar Book/
  Wonderful Tonight — Eric Clapton/
    Chordie/
      Sheet.pdf
    www.jianpu.cn/
      Sheet.png
```

The same song+source is not downloaded again. Older flat folders like
`Song — source` still appear in the library, grouped under the song title.

### 4. Manage My Library

1. Click **Show My Library**.
2. Use **Search your library** to filter downloaded folders.
3. Click the arrow or song title to show each source subfolder and its pages.
4. Click **Open** beside a page to view it.
5. Click **Open Folder** to reveal the song folder (or a source with **Open**).
6. Click **Delete** to remove the song and all of its source subfolders.

Use **Search Results** to return to the current result list without searching
again. Click **Refresh** if files were added, moved, or removed outside the app.

### Supported downloaded files

- PDF
- MusicXML (`.musicxml`, `.xml`, `.mxl`)
- Guitar Pro (`.gp`, `.gp3`, `.gp4`, `.gp5`, `.gpx`)
- Images (`.png`, `.jpg`, `.jpeg`, `.webp`)

Some websites provide an interactive viewer rather than downloadable files. In
that case, use **View Source**; the app will not bypass logins, paywalls, or DRM.

---

## 中文指南（吉他书）

**Guitar Book（吉他书）** 是一款适用于 macOS 与 Windows 的轻量桌面应用，用于搜索吉他谱 / 钢琴谱，并把下载内容整理到本地曲库。

基于 React、TypeScript 与 Rust（Tauri 2）构建。

### 下载安装包

安装包发布在
[GitHub Releases](https://github.com/yyeatgrass/guitar-book/releases)。

| 平台 | 文件 |
| --- | --- |
| macOS Apple Silicon（M1/M2/M3/M4） | `Guitar.Book_*_aarch64.dmg` |
| macOS Intel | `Guitar.Book_*_x64.dmg` |
| Windows | `Guitar.Book_*-setup.exe` 或 `Guitar.Book_*_en-US.msi` |

若提示「无法打开，因为此 Mac 不支持该应用程序」，说明下载了错误的 CPU 版本：
Intel Mac 请用 `*_x64.dmg`，Apple Silicon 请用 `*_aarch64.dmg`。

### 功能概览

- 支持歌曲名模糊搜索，艺人名可选
- 可选择吉他谱或钢琴谱
- 多来源目录：简谱之家、吉他派、Chordie、Ultimate Guitar、Songsterr、Wikimedia Commons
- 通过百度、搜狗、360、Google、Yahoo、Bing 扩大中文与国际网页发现范围
- 结果按来源混合排列，避免单一网站占满整页
- 仅显示实际匹配的页面，空来源不会插入占位项
- **View Source** 打开原始网页
- 当存在可直接保存的 PDF / 图片 / MusicXML / Guitar Pro 文件时显示 **Download**
- 每次下载都会放入带来源标注的独立歌曲子文件夹
- 可自定义本地曲库目录
- 支持展开多页曲谱文件夹，并提供打开文件 / 打开文件夹操作

本应用不会绕过登录、付费墙、DRM 或其他访问限制。请遵守各来源网站的版权、购买与访问条款。

### 安装应用

#### macOS

1. 从 [Releases](https://github.com/yyeatgrass/guitar-book/releases) 下载与你的 Mac 匹配的 `.dmg`：
   Apple Silicon 用 `*_aarch64.dmg`，Intel 用 `*_x64.dmg`。
2. 打开磁盘镜像，将 **Guitar Book** 拖入「应用程序」。
3. 从「应用程序」或 Spotlight 打开应用。

发布版未签名。若 macOS 提示无法打开，请对应用按住 Control 再点击，选择
**打开**，并再次确认 **打开**。

#### Windows

1. 从 [Releases](https://github.com/yyeatgrass/guitar-book/releases) 下载 `.exe` 或 `.msi` 安装包。
2. 运行安装程序并按提示完成安装。
3. 若窗口为空白，请安装 Microsoft WebView2 Runtime。

### 使用指南

#### 1. 选择下载保存位置

默认曲库目录为 `Downloads/Guitar Book`。若要更换位置：

1. 点击 **Choose Library Folder…**。
2. 选择或新建文件夹。
3. 确认后，之后的下载都会保存到该目录。

随时可点击 **Open Folder**，在 Finder 或文件资源管理器中打开该目录。

#### 2. 搜索曲谱

1. 在 **Song name** 中输入歌曲名。
2. 可选在 **Artist** 中输入演唱者或作曲者（同名歌曲时很有用）。
3. 在 **Sheet type** 下选择 **Guitar**（吉他）或 **Piano**（钢琴）。
4. 点击 **Search Sheets**，或按 Enter。

搜索支持中英文歌名，并容忍少量拼写误差。每次查询都会在多个目录与搜索引擎中检查，包括简谱之家、吉他派、Chordie、Ultimate Guitar、Songsterr、Wikimedia Commons、Google、百度、搜狗、360、Yahoo 与 Bing。搜索前请先选好吉他或钢琴。

搜索过程中，状态栏可能会提示正在检查网络来源。部分引擎若出现验证码或需要 JavaScript，返回结果可能较少。若没有结果，可尝试官方曲名、去掉标点，或补上艺人名。

#### 3. 使用搜索结果

- **View Source**：打开原始网页，建议对每个结果都先查看曲谱内容与来源条款。
- **Download**：仅在来源提供可直接保存的支持格式文件时出现（或简谱之家可提取图片时）。
- Chordie、Ultimate Guitar、Songsterr 等互动站通常只能 **View Source**。
- 下载完成后按钮会变为 **Downloaded**，并加入 **My Library**。
- **Google Images** 与 **Baidu Images / 百度图片** 会在浏览器中打开更广泛的图片搜索。手动保存图片前，请先核对来源页面及其使用权限。

下载按 `歌曲 / 来源 / 曲谱文件` 分层存放，例如：

```text
Guitar Book/
  Wonderful Tonight — Eric Clapton/
    Chordie/
      Sheet.pdf
    www.jianpu.cn/
      Sheet.png
```

同一歌曲同一来源不会重复下载。旧的扁平文件夹（如 `歌曲 — 来源`）仍会显示在曲库中，并按歌名归组。

#### 4. 管理我的曲库（My Library）

1. 点击 **Show My Library**。
2. 使用 **Search your library** 筛选已下载文件夹。
3. 点击箭头或歌曲标题，展开各来源子文件夹及其页面。
4. 点击某页旁的 **Open** 打开查看。
5. 点击 **Open Folder** 打开歌曲文件夹（或用来源旁的 **Open** 打开该来源）。
6. 点击 **Delete** 删除该歌曲及其全部来源子文件夹。

点击 **Search Results** 可返回当前搜索结果列表，无需重新搜索。若在应用外增删或移动了文件，点击 **Refresh** 刷新。

#### 支持下载的文件类型

- PDF
- MusicXML（`.musicxml`、`.xml`、`.mxl`）
- Guitar Pro（`.gp`、`.gp3`、`.gp4`、`.gp5`、`.gpx`）
- 图片（`.png`、`.jpg`、`.jpeg`、`.webp`）

部分网站只提供在线互动查看器，没有可直接下载的文件。此时请使用 **View Source**；应用不会绕过登录、付费墙或 DRM。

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
