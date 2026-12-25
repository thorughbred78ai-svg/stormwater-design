# API 說明 / API Reference — stormwater-design

依 `src/main.rs` 實際路由盤點（axum）。固定綁 `127.0.0.1:8893`（無 `BIND_ADDR` 環境變數），無登入驗證、無 API key。**全部唯讀，無寫入端點。**
Inventoried from the actual routes in `src/main.rs`. Fixed bind `127.0.0.1:8893`, no authentication, all endpoints read-only.

| 方法 Method | 路徑 Path | 說明 Description |
|---|---|---|
| GET | `/` | 前端頁面 HTML（內嵌於 binary） |
| GET | `/api/health` | 健康檢查（含條文數） |
| GET | `/api/regulations` | 全部條文 JSON |
| GET | `/api/search?q=...` | 關鍵字檢索 |
| POST | `/api/ask` | 問答查詢（本地檢索，非 AI 生成） |

## GET /api/health

```bash
curl http://127.0.0.1:8893/api/health
# {"status":"ok","regulations":19}
```

`regulations` 為內嵌條文筆數（`data/regulations.json` 陣列長度）。

## GET /api/regulations

回傳全部條文 JSON 陣列（中文原文）。每筆欄位：`id`、`chapter`、`section`、`chapterName`、`article`、`title`、`badge`、`badgeLabel`、`keywords`（陣列）、`content`（HTML 字串）。

```bash
curl http://127.0.0.1:8893/api/regulations
```

## GET /api/search?q=關鍵字

空格分隔多個詞，逐詞比對標題（+10）、關鍵字（+8）、章名（+5）、內文（+2），整句命中標題/關鍵字另 +5；依 score 降冪回傳。`q` 省略或為空時回 `count:0`（非錯誤）。

```bash
curl -G http://127.0.0.1:8893/api/search --data-urlencode 'q=逕流係數'
# {"q":"逕流係數","count":N,"hits":[{"id":"...","chapter":"第二章","article":"2-1",
#   "title":"...","chapter_name":"計畫流量","score":18,"snippet":"（內文前250字）…"}]}
```

`snippet` 為內文去除 HTML 標籤後前 250 字，超過時以 `…` 結尾。

## POST /api/ask

Body：`{"q":"問題"}`。與 search 相同檢索邏輯，回傳另含 `note`（本地檢索提醒）。`q` 空白回 `400 {"error":"q required"}`；body 非合法 JSON 或缺 `q` 時由 axum 回 400/422。

```bash
curl -X POST http://127.0.0.1:8893/api/ask -H 'content-type: application/json' \
  -d '{"q":"出水高如何決定"}'
# {"q":"出水高如何決定","count":N,"hits":[...],
#  "note":"本地規範檢索，非 AI 生成；規範內容僅供查詢參考，設計應以主管機關最新公告為準。"}
```

## 環境變數 / Environment

| 變數 | 預設 | 說明 |
|---|---|---|
| `IDLE_TIMEOUT_SECS` | `600` | 閒置自動結束秒數；`0` 為常駐（socket activation 時由 socket 喚醒） |

綁定位址寫死 `127.0.0.1:8893`，不可由環境變數更改。

## 安全與限制 / Security & limitations

僅綁本機、無登入、唯讀。條文為摘要整理非全文，數值引用前請核對主管機關最新公告，並經專業技師檢核。
Localhost only, no login, read-only. Articles are compiled summaries; verify against the latest official announcement.
