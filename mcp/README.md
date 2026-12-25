# MCP 整合說明 / MCP Integration — stormwater-design

**本專案未內建 MCP server**，binary 不提供 MCP（Model Context Protocol）端點。以下為建議的 tool 映射與自行包裝 HTTP API 的範例；範例未隨專案發布、未經專案測試，採用前請自行驗證。
**This project does not ship a built-in MCP server.** Below is a suggested tool mapping and an example HTTP-to-MCP wrapper you can build yourself; the example is not shipped or tested with this project.

## 建議 tool 映射 / Suggested tool mapping

全部唯讀，無寫入 tool。

| 建議 tool | 對應 HTTP | 說明 |
|---|---|---|
| `stormwater_health` | `GET /api/health` | 確認服務存活與條文數 |
| `stormwater_search` | `GET /api/search?q=...` | 關鍵字檢索（空格分隔多詞），回傳條文摘要與分數 |
| `stormwater_ask` | `POST /api/ask` | 自然語言問題檢索（本地關鍵字比對，非 AI 生成） |
| `stormwater_regulations` | `GET /api/regulations` | 全部條文 JSON（content 為 HTML）；資料量較大，建議只在需要全文時呼叫 |

## HTTP-to-MCP wrapper 範例 / Example wrapper

以 Python 官方 MCP SDK（`mcp` 套件，FastMCP）包裝本機 HTTP API 的最小範例（需自行安裝 `mcp`、`httpx`，並先啟動本服務於 `127.0.0.1:8893`）：

```python
# stormwater_mcp_wrapper.py — example only, not shipped with this project
import httpx
from mcp.server.fastmcp import FastMCP

BASE = "http://127.0.0.1:8893"
mcp = FastMCP("stormwater-design")

@mcp.tool()
def stormwater_health() -> dict:
    """Check whether the local stormwater-design service is up."""
    return httpx.get(f"{BASE}/api/health", timeout=5).json()

@mcp.tool()
def stormwater_search(q: str) -> dict:
    """Keyword-search Taiwan stormwater-sewer design standard articles.
    Space-separated terms; returns ranked hits with snippets (Chinese)."""
    return httpx.get(f"{BASE}/api/search", params={"q": q}, timeout=5).json()

@mcp.tool()
def stormwater_ask(q: str) -> dict:
    """Ask a question; local keyword retrieval over the standard articles,
    not AI generation. Verify values against the latest official text."""
    return httpx.post(f"{BASE}/api/ask", json={"q": q}, timeout=5).json()

if __name__ == "__main__":
    mcp.run()
```

MCP client 設定範例（依各 client 格式調整）：

```json
{
  "mcpServers": {
    "stormwater-design": {
      "command": "python3",
      "args": ["/path/to/stormwater_mcp_wrapper.py"]
    }
  }
}
```

## 安全 / Safety

- Wrapper 與服務都只應在本機執行；服務無登入驗證（唯讀），勿將 wrapper 或 `8893` port 對外暴露。
- 條文為摘要整理，tool 回傳內容引用前須核對主管機關最新公告。
- Keep both wrapper and service local-only. Articles are summaries; verify before citing.
