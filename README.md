# 雨水下水道設計規範查詢系統（stormwater-design）

創作者：HHHuang。授權：MIT（見 LICENSE）。

Rust axum 單一服務，將原單檔 HTML 查詢系統改為後端提供規範資料與檢索 API，前端頁面內嵌 binary。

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

無 localStorage 資料，故無持久化需求。

## 建置與執行

```bash
cargo build --release
./target/release/stormwater-design
# 開啟 http://127.0.0.1:8893
```

## 規範來源與著作權說明

條文內容整理自台灣雨水下水道相關設計規範與手冊（下水道法、下水道工程設施標準、雨水下水道系統規劃作業手冊、各地雨水下水道設計規範等，主管機關為內政部國土管理署及各地方政府）。本專案程式碼以 MIT 授權開放；規範條文之著作權歸原主管機關/出版者所有，本系統僅供查詢參考，實際設計應以主管機關最新公告版本為準，並經專業技師檢核。

## 限制

- 條文為摘要整理，非規範全文；數值引用前請核對最新公告
- 問答為關鍵字檢索，非 AI 生成回答
- 前端字型走 Google Fonts CDN，離線時以系統字型顯示
