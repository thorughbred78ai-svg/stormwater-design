---
name: stormwater-design
description: 查詢本機雨水下水道設計規範查詢系統（stormwater-design，127.0.0.1:8893）。當使用者詢問台灣雨水下水道設計規範條文（如逕流係數、重現期、出水高、管渠水理、滯洪調洪），或要啟動/檢查此服務、詢問其 API/MCP 整合方式時使用。本地關鍵字檢索，非 AI 生成，條文為摘要整理。
---

# 雨水下水道設計規範查詢系統 / Stormwater Sewer Design Standards Reference

創作者 Creator：HHHuang，MIT 授權（程式碼）。規範條文著作權歸原主管機關／出版者，本系統僅供查詢參考。
Code is MIT; copyright in the standard articles belongs to the competent authorities/publishers. Reference only.

## 用途 / Purpose

- 7 章 19 條規範條文瀏覽、關鍵字搜尋、問答查詢（後端本地檢索，依標題/關鍵字/內文評分；不需外部 AI 金鑰、不連外呼叫 AI）。
- Agent 可直接呼叫唯讀 API 取得相關條文與摘要，再向使用者說明並註明來源與「以主管機關最新公告為準」。
- Local keyword search over 19 compiled standard articles; no external AI is called. API responses remain in the original Chinese.

## 安裝與啟動 / Install & run

```bash
# 方式一：Release binary（Linux x86_64，見 GitHub Releases v1.0.0）下載後直接執行
./stormwater-design               # http://127.0.0.1:8893

# 方式二：原始碼
git clone https://github.com/thorughbred78ai-svg/stormwater-design.git
cd stormwater-design
cargo run --release               # http://127.0.0.1:8893
```

綁定位址固定 `127.0.0.1:8893`（無 `BIND_ADDR` 環境變數）。`IDLE_TIMEOUT_SECS` 預設 600，閒置自動結束（0 為常駐）；支援 systemd socket activation，unit 範例見 `systemd/`。

啟動後先驗證：`curl http://127.0.0.1:8893/api/health` 應回 `{"status":"ok","regulations":19}`（條文數以實際回傳為準）。

## API 端點 / Endpoints

完整說明見 [docs/API.md](docs/API.md)。全部唯讀，無寫入端點。

| 方法 | 路徑 | 用途 |
|---|---|---|
| GET | `/` | 前端頁面（HTML） |
| GET | `/api/health` | 健康檢查（含條文數） |
| GET | `/api/regulations` | 全部條文 JSON（中文原文，content 為 HTML） |
| GET | `/api/search?q=關鍵字` | 關鍵字檢索（空格分隔多詞） |
| POST | `/api/ask` | 問答查詢，body `{"q":"問題"}`（檢索，非生成） |

```bash
curl http://127.0.0.1:8893/api/health
curl -G http://127.0.0.1:8893/api/search --data-urlencode 'q=逕流係數'
curl -X POST http://127.0.0.1:8893/api/ask -H 'content-type: application/json' \
  -d '{"q":"出水高如何決定"}'
```

## 輸入輸出 / I/O

- 搜尋/問答回傳 `{q, count, hits:[{id, chapter, article, title, chapter_name, score, snippet}]}`，依 score 降冪；`snippet` 為內文去 HTML 後前 250 字。`/api/ask` 另含 `note` 提醒。`q` 為空：search 回 `count:0`，ask 回 `400 {"error":"q required"}`。
- 需要條文全文時用 `/api/regulations` 依 `id` 對應，`content` 為 HTML，需自行去標籤。
- 引用數值時務必註明條文編號（如 2-1）並提醒核對最新公告；不要把摘要當規範全文。

## 限制與安全 / Limitations & safety

- 僅綁 `127.0.0.1`、**無登入驗證**（唯讀服務，風險較低，但仍勿擅自對外暴露；對外須自行加反向代理與驗證）。
- 無寫入端點，不會更動任何資料。
- 條文為摘要整理、非規範全文；問答為關鍵字檢索、非 AI 生成回答；實際設計應以主管機關最新公告之中文原文為準，並經專業技師檢核。
- 前端字型走 Google Fonts CDN，離線時以系統字型顯示（API 不受影響）。

## MCP

本專案**未內建 MCP server**。建議 tool 映射與 HTTP-to-MCP wrapper 範例見 [mcp/README.md](mcp/README.md)。
No built-in MCP server; see [mcp/README.md](mcp/README.md) for a suggested tool mapping and wrapper example.
