# Taiwan Stormwater Design Lookup — Regulations, searchable

> **Maintenance status: frozen / 維護狀態：凍結。** No new features; security/dependency fixes only. For active development see [storm-sewer-analyzer](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer) (storm sewer analyzer). 本專案已凍結新功能，僅修安全與依賴問題；現役開發請見 [storm-sewer-analyzer](https://github.com/thorughbred78ai-svg/storm-sewer-analyzer)。


> **Pain point:** Stormwater design rules hide in PDFs. This makes the regulation searchable with an API for engineers.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/stormwater-design && cd stormwater-design && cargo run --release → http://127.0.0.1:8893`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 雨水下水道設計規範查詢系統（stormwater-design）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/stormwater-design)](https://github.com/thorughbred78ai-svg/stormwater-design/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/stormwater-design.git && cd stormwater-design && cargo run --release`，然後開啟 <http://127.0.0.1:8893>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/stormwater-design/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。

Rust axum 單一服務，將原單檔 HTML 查詢系統改為後端提供規範資料與檢索 API，前端頁面內嵌 binary。

## 語言切換

頁首有 **繁中 / EN** 按鈕，可即時切換繁體中文/English：介面字串（標題/章節/條文標題/標籤/按鈕/placeholder/搜尋與問答結果/錯誤訊息）與規範條文內容雙語，動態載入的搜尋與問答結果即時翻譯，偏好存 localStorage（`stormwater-design-lang`）。英文模式下可用英文術語搜尋與提問（如 runoff coefficient、return period、freeboard），系統會對應回原中文關鍵字檢索；快速標籤顯示英譯但查詢值保留原值。儲存與 API 資料格式不變：規範資料（`data/regulations.json` 與 `/api/regulations`、`/api/search`、`/api/ask` 回傳）維持中文原文，僅前端顯示翻譯。條文英譯僅供理解，實際設計仍以主管機關公告之中文規範原文為準。

## 功能

- 章節瀏覽：7 章 19 條（總則、計畫流量、管渠水理設計、附屬設施設計、管道埋設設計、管材與施工、防洪與調洪設計）
- 關鍵字搜尋與條文卡片、公式/表格/規範標籤
- 問答查詢：後端本地規範檢索（`POST /api/ask`），依標題/關鍵字/內文評分回傳相關條文與摘要；不需外部 AI 金鑰、不連外呼叫 AI 服務
- 規範資料 API：`GET /api/regulations`（JSON）、`GET /api/search?q=逕流係數`、`GET /api/health`

原 HTML 的 AI 問答直連 Anthropic API 且未帶金鑰，實際會失敗後走本地關鍵字 fallback；Rust 版直接以本地檢索實作，避免金鑰暴露與外部依賴。

## 架構

- `src/main.rs`：axum 服務，綁 `127.0.0.1:8893`
- `src/index.html`：前端頁面（內嵌）
- `data/regulations.json`：規範條文資料（由原 HTML 擷取，內嵌於 binary）

除語言偏好外無 localStorage 資料，故無資料持久化需求。

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/status`、`/search`、`/ask`、`/chapters`、`/subscribe` 指令查詢與訂閱推播（去重）。token 只走 `TELEGRAM_BOT_TOKEN` 環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## 建置與執行

```bash
cargo build --release
./target/release/stormwater-design
# 開啟 http://127.0.0.1:8893
```

## 規範來源與著作權說明

條文內容整理自台灣雨水下水道相關設計規範與手冊（下水道法、下水道工程設施標準、雨水下水道系統規劃作業手冊、各地雨水下水道設計規範等，主管機關為內政部國土管理署及各地方政府）。本專案程式碼以 MIT 授權開放；規範條文之著作權歸原主管機關/出版者所有，本系統僅供查詢參考，實際設計應以主管機關最新公告版本為準，並經專業技師檢核。

## systemd socket activation（閒置自動停）

程式支援 systemd socket activation（無額外依賴）：由 `stormwater-design.socket`
常駐監聽 `127.0.0.1:8893`，第一個連線進來才喚醒 `stormwater-design.service`
（systemd 以 fd 3 傳入 listening socket，程式偵測 `LISTEN_FDS` 後接手）；
閒置超過 `IDLE_TIMEOUT_SECS` 秒（service 預設 600，設 0 停用）程式自行
以 exit 0 結束（`Restart=on-failure` 不會重啟），socket 仍在，下次連線
再喚醒。直接執行 binary（無 `LISTEN_FDS`）則照常自行 bind。

unit 範例在 [`systemd/`](systemd/)：

```bash
cp systemd/stormwater-design.service systemd/stormwater-design.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now stormwater-design.service   # service 不要 enable
systemctl --user enable --now stormwater-design.socket     # 只 enable socket
curl http://127.0.0.1:8893/                   # 首次連線喚醒
```

## 限制

- 條文為摘要整理，非規範全文；數值引用前請核對最新公告
- 問答為關鍵字檢索，非 AI 生成回答
- 前端字型走 Google Fonts CDN，離線時以系統字型顯示

## 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；以 `cargo build --release --no-default-features` 可改回系統分配器。小型服務建議設定環境變數 `MIMALLOC_ARENA_EAGER_COMMIT=0` 降低閒置 RSS。

## English

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/stormwater-design)](https://github.com/thorughbred78ai-svg/stormwater-design/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/stormwater-design.git && cd stormwater-design && cargo run --release`, then open <http://127.0.0.1:8893>. Prebuilt binaries (Linux x86_64) are on [Releases](https://github.com/thorughbred78ai-svg/stormwater-design/releases).

Creator: HHHuang. License: MIT (see LICENSE).

A single Rust axum service that turns the original single-file HTML reference system into a backend providing standard data and a search API, with the front-end page embedded in the binary.

## Language toggle

A **繁中 / EN** toggle in the header switches instantly between Traditional Chinese and English: UI strings (title, chapters, article titles, labels, buttons, placeholders, search and Q&A results, error messages) and the standard article content are bilingual; dynamically loaded search and Q&A results are translated live, and the preference is stored in localStorage (`stormwater-design-lang`). In English mode you can search and ask with English terms (e.g. runoff coefficient, return period, freeboard); the system maps them back to the original Chinese keywords for retrieval, and quick tags display in English while their query values keep the original text. Stored and API data formats are unchanged: the standard data (`data/regulations.json` and the responses of `/api/regulations`, `/api/search` and `/api/ask`) remains in the original Chinese and is only translated for front-end display. English translations of the articles are for understanding only; actual design shall follow the Chinese standard as announced by the competent authority.

## Features

- Chapter browsing: 7 chapters, 19 articles (General Provisions, Design Flow, Conduit Hydraulic Design, Appurtenance Design, Pipe Installation Design, Pipe Materials and Construction, Flood Control and Detention Design)
- Keyword search with article cards and formula/table/standard labels
- Q&A lookup: local standard search on the backend (`POST /api/ask`), scoring by title/keywords/body and returning related articles with summaries; no external AI key is needed and no external AI service is called
- Standard data API: `GET /api/regulations` (JSON), `GET /api/search?q=逕流係數`, `GET /api/health`

The original HTML's AI Q&A connected directly to the Anthropic API without a key and in practice failed over to a local keyword fallback; the Rust version implements local search directly, avoiding key exposure and external dependencies.

## Architecture

- `src/main.rs`: axum service, bound to `127.0.0.1:8893`
- `src/index.html`: front-end page (embedded)
- `data/regulations.json`: standard article data (extracted from the original HTML, embedded in the binary)

Apart from the language preference there is no localStorage data, so no data persistence is needed.

## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/status`, `/search`, `/ask`, `/chapters`, `/subscribe` queries plus deduplicated subscription pushes. Token via `TELEGRAM_BOT_TOKEN` environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

## Build and run

```bash
cargo build --release
./target/release/stormwater-design
# Open http://127.0.0.1:8893
```

## Standard sources and copyright

The article content is compiled from Taiwan stormwater-sewer design standards and manuals (the Sewerage Act, the Standards for Sewerage Engineering Facilities, the Stormwater Sewer System Planning Manual, local stormwater sewer design standards, etc.; the competent authorities are the National Land Management Agency, Ministry of the Interior, and local governments). This project's code is released under the MIT license; copyright in the standard articles belongs to the original competent authorities/publishers. This system is for reference only; actual design shall follow the latest version announced by the competent authority and be checked by a licensed professional engineer.

## systemd socket activation (idle auto-exit)

The program supports systemd socket activation (no extra dependencies): `stormwater-design.socket` permanently listens on `127.0.0.1:8893`, and the first incoming connection wakes `stormwater-design.service` (systemd passes the listening socket as fd 3; the program detects `LISTEN_FDS` and takes over). After idling longer than `IDLE_TIMEOUT_SECS` seconds (service default 600; set 0 to disable), the program exits by itself with exit code 0 (`Restart=on-failure` will not restart it); the socket remains and the next connection wakes it again. Running the binary directly (without `LISTEN_FDS`) binds as usual.

Example units are in [`systemd/`](systemd/):

```bash
cp systemd/stormwater-design.service systemd/stormwater-design.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now stormwater-design.service   # do not enable the service
systemctl --user enable --now stormwater-design.socket     # enable only the socket
curl http://127.0.0.1:8893/                   # first connection wakes it
```

## Limitations

- The articles are compiled summaries, not the full text of the standard; verify values against the latest announcement before citing them
- The Q&A is keyword search, not AI-generated answers
- Front-end fonts are loaded from the Google Fonts CDN; offline, system fonts are used

## Memory allocator

The global allocator is [mimalloc](https://github.com/microsoft/mimalloc) (feature `mimalloc`, enabled by default); build with `cargo build --release --no-default-features` to return to the system allocator. For small services, setting the environment variable `MIMALLOC_ARENA_EAGER_COMMIT=0` is recommended to reduce idle RSS.

## AI Agent / Skill / MCP

- **Skill**：[SKILL.md](SKILL.md) — AI agent 操作指南（觸發情境、啟動方式、API、限制與安全）。服務綁 `127.0.0.1:8893`、無登入驗證。唯讀規範檢索 API（`GET /api/regulations`、`GET /api/search`、`POST /api/ask`），本地關鍵字檢索、非 AI 生成。
- **API**：[docs/API.md](docs/API.md) — 依實際路由盤點的端點表、curl 範例與錯誤格式。
- **MCP**：本專案**未內建 MCP server**；建議 tool 映射與 HTTP-to-MCP wrapper 範例見 [mcp/README.md](mcp/README.md)。

- **Skill**: [SKILL.md](SKILL.md) — AI agent operating guide (triggers, startup, API, limitations & safety). Binds `127.0.0.1:8893`, no login. Read-only standards search API (`GET /api/regulations`, `GET /api/search`, `POST /api/ask`); local keyword retrieval, not AI generation.
- **API**: [docs/API.md](docs/API.md) — endpoint table inventoried from the actual routes, curl examples, error formats.
- **MCP**: no built-in MCP server; see [mcp/README.md](mcp/README.md) for a suggested tool mapping and an HTTP-to-MCP wrapper example.

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖台，PMTiles 不適用，明示 cannot_judge。
- 離線行為：本機服務（127.0.0.1:8893）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。
