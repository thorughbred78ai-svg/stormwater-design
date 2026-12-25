#!/usr/bin/env python3
"""Telegram query/push example for stormwater-design.

Standard library only. The bot token is read from the environment and is
never stored in this repository. Only chat IDs listed in
TELEGRAM_ALLOWED_CHAT_IDS may query or subscribe; others can only use /id.
Only public design-code articles are queried.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

API_BASE = os.environ.get("STORMWATER_API_BASE", "http://127.0.0.1:8893").rstrip("/")
STATE_PATH = Path(os.environ.get("TELEGRAM_STATE_PATH", "telegram_subscriptions.json"))
PUSH_INTERVAL_SECS = int(os.environ.get("TELEGRAM_PUSH_INTERVAL_SECS", "1800"))
MAX_MESSAGE = 3900

HELP = """雨水下水道設計規範查詢 / Stormwater design code lookup
/status、/summary [關鍵字] - 規範總數／符合關鍵字條文
/search <關鍵字> - 關鍵字搜尋條文
/ask <問題> - 本地規範檢索問答（非 AI 生成）
/chapters - 章節與條文數
/subscribe [關鍵字] - 訂閱符合關鍵字之新條文推播
/unsubscribe - 取消訂閱
/subscriptions - 查看訂閱
/id - 顯示 chat id（設定白名單用）
也可直接輸入：狀態、彙總"""


def allowed_chat_ids() -> set[str]:
    raw = os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "")
    return {part.strip() for part in raw.split(",") if part.strip()}


def is_authorized(chat_id: Any) -> bool:
    return str(chat_id) in allowed_chat_ids()


def api_get(path: str, params: dict[str, Any] | None = None) -> Any:
    url = API_BASE + path
    if params:
        url += "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as resp:
        body = resp.read().decode("utf-8")
    return json.loads(body) if body.strip() else None


def api_get_text(path: str) -> str:
    req = urllib.request.Request(API_BASE + path)
    with urllib.request.urlopen(req, timeout=30) as resp:
        return resp.read().decode("utf-8")


def api_post(path: str, payload: dict[str, Any]) -> Any:
    req = urllib.request.Request(
        API_BASE + path,
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json", "Accept": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.loads(resp.read().decode("utf-8"))


def clip(text: str) -> str:
    return text if len(text) <= MAX_MESSAGE else text[: MAX_MESSAGE - 20] + "\n…（已截斷）"


def state_hash(value: Any) -> str:
    raw = json.dumps(value, ensure_ascii=False, sort_keys=True).encode("utf-8")
    return hashlib.sha256(raw).hexdigest()[:16]


def _matches(item: dict[str, Any], keyword: str) -> bool:
    if not keyword:
        return True
    hay = " ".join(str(item.get(k) or "") for k in
                   ("chapterName", "article", "title")) + " " + " ".join(item.get("keywords") or [])
    return keyword.lower() in hay.lower()


def snapshot(keyword: str = "") -> dict[str, Any]:
    health = api_get("/api/health")
    regs = api_get("/api/regulations") or []
    matched = [r for r in regs if _matches(r, keyword)]
    lines = ["📘 雨水下水道設計規範",
             f"服務狀態：{health.get('status', '?')}｜條文總數：{health.get('regulations', len(regs))}"]
    if keyword:
        lines.append(f"符合「{keyword}」：{len(matched)} 條")
    for r in matched[:5]:
        lines.append(f"・{r.get('chapterName', '')} {r.get('article', '')} {r.get('title', '')}")
    lines.append("規範內容僅供查詢參考，設計應以主管機關最新公告為準。")
    return {"ids": [str(r.get("id")) for r in matched if r.get("id")],
            "summary": "\n".join(lines)}


def _format_hits(data: dict[str, Any], heading: str) -> str:
    hits = data.get("hits") or []
    if not hits:
        return f"{heading}\n查無符合條文，請換關鍵字（例：逕流係數、重現期、出水高）。"
    lines = [f"{heading}（共 {data.get('count', len(hits))} 條，顯示 {min(5, len(hits))} 條）"]
    for h in hits[:5]:
        lines.append(f"\n【{h.get('chapter_name', '')} {h.get('article', '')} {h.get('title', '')}】")
        if h.get("snippet"):
            lines.append(str(h["snippet"]))
    if data.get("note"):
        lines.append(f"\n{data['note']}")
    return "\n".join(lines)


def extra_command(command: str, arg: str) -> str | None:
    if command == "/search":
        if not arg:
            return "用法：/search 逕流係數"
        return _format_hits(api_get("/api/search", {"q": arg}), f"🔎 搜尋：{arg}")
    if command == "/ask":
        if not arg:
            return "用法：/ask 重現期如何決定？"
        return _format_hits(api_post("/api/ask", {"q": arg}), f"💬 問答檢索：{arg}")
    if command == "/chapters":
        regs = api_get("/api/regulations") or []
        counts: dict[str, int] = {}
        for r in regs:
            name = str(r.get("chapterName") or r.get("chapter") or "?")
            counts[name] = counts.get(name, 0) + 1
        return "📑 章節\n" + "\n".join(f"・{k}：{v} 條" for k, v in counts.items())
    return None


def load_state() -> dict[str, Any]:
    if not STATE_PATH.exists():
        return {"subscriptions": {}}
    try:
        data = json.loads(STATE_PATH.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {"subscriptions": {}}
    if not isinstance(data.get("subscriptions"), dict):
        data["subscriptions"] = {}
    return data


def save_state(state: dict[str, Any]) -> None:
    tmp = STATE_PATH.with_suffix(STATE_PATH.suffix + ".tmp")
    tmp.write_text(json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8")
    tmp.replace(STATE_PATH)


def subscribe(chat_id: Any, keyword: str, state: dict[str, Any]) -> str:
    snap = snapshot(keyword)
    state["subscriptions"][str(chat_id)] = {
        "keyword": keyword,
        "seen_ids": snap["ids"],
    }
    save_state(state)
    scope = keyword or "全部"
    return f"已訂閱「{scope}」推播（目前 {len(snap['ids'])} 項作為基準，不補推舊資料）。"


def new_push_messages(state: dict[str, Any]) -> list[tuple[str, str]]:
    """Return (chat_id, text) for new/changed items; updates seen ids (dedup)."""
    messages: list[tuple[str, str]] = []
    changed = False
    for chat_id, sub in list(state.get("subscriptions", {}).items()):
        keyword = str(sub.get("keyword") or "")
        try:
            snap = snapshot(keyword)
        except Exception:
            continue  # platform down: keep baseline, retry next interval
        seen = set(sub.get("seen_ids") or [])
        fresh = [i for i in snap["ids"] if i not in seen]
        if fresh:
            messages.append((chat_id, clip(
                f"🔔 雨水下水道設計規範查詢 有新資料／狀態變更（{keyword or '全部'}，新增 {len(fresh)} 項）\n\n"
                + snap["summary"])))
        sub["seen_ids"] = snap["ids"]
        changed = True
    if changed:
        save_state(state)
    return messages


def handle_text(chat_id: Any, text: str, state: dict[str, Any]) -> str:
    text = (text or "").strip()
    if text in {"/id", "id"}:
        return f"chat id: {chat_id}\n請將此值加入 TELEGRAM_ALLOWED_CHAT_IDS 後重新啟動。"
    if not is_authorized(chat_id):
        return "未授權的 chat。請先傳 /id，並由管理者加入白名單。"
    aliases = {"狀態": "/status", "彙總": "/summary", "訂閱": "/subscribe"}
    if text in aliases:
        text = aliases[text]
    parts = text.split(maxsplit=1)
    command = parts[0].split("@", 1)[0].lower() if parts else ""
    arg = parts[1].strip() if len(parts) > 1 else ""
    try:
        if command in {"/start", "/help"}:
            return HELP
        if command in {"/status", "/summary"}:
            return clip(snapshot(arg)["summary"])
        if command == "/subscribe":
            return subscribe(chat_id, arg, state)
        if command == "/unsubscribe":
            existed = state["subscriptions"].pop(str(chat_id), None) is not None
            save_state(state)
            return "已取消訂閱。" if existed else "目前沒有訂閱。"
        if command == "/subscriptions":
            sub = state["subscriptions"].get(str(chat_id))
            return f"目前訂閱：{sub.get('keyword') or '全部'}" if sub else "目前沒有訂閱。"
        extra = extra_command(command, arg)
        if extra is not None:
            return clip(extra)
    except Exception as exc:  # keep bot alive; never echo token-bearing URLs
        return f"查詢失敗：{type(exc).__name__}。請確認本機平台已啟動（{API_BASE}）。"
    return HELP


class Telegram:
    def __init__(self, token: str):
        self.base = f"https://api.telegram.org/bot{token}"

    def call(self, method: str, payload: dict[str, Any]) -> dict[str, Any]:
        req = urllib.request.Request(
            f"{self.base}/{method}",
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
        )
        with urllib.request.urlopen(req, timeout=40) as resp:
            return json.loads(resp.read().decode("utf-8"))

    def send(self, chat_id: Any, text: str) -> None:
        self.call("sendMessage", {"chat_id": chat_id, "text": clip(text),
                                  "disable_web_page_preview": True})


def run_bot() -> int:
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    if not token:
        print("TELEGRAM_BOT_TOKEN is required", file=sys.stderr)
        return 2
    if not allowed_chat_ids():
        print("TELEGRAM_ALLOWED_CHAT_IDS is empty; only /id will answer", file=sys.stderr)
    tg = Telegram(token)
    state = load_state()
    offset = 0
    next_push = time.monotonic() + PUSH_INTERVAL_SECS
    while True:
        try:
            data = tg.call("getUpdates", {"offset": offset, "timeout": 5})
            for update in data.get("result", []):
                offset = max(offset, int(update.get("update_id", 0)) + 1)
                message = update.get("message") or {}
                chat_id = (message.get("chat") or {}).get("id")
                if chat_id is not None and message.get("text"):
                    tg.send(chat_id, handle_text(chat_id, message["text"], state))
            if time.monotonic() >= next_push:
                for chat_id, text in new_push_messages(state):
                    if is_authorized(chat_id):
                        tg.send(chat_id, text)
                next_push = time.monotonic() + PUSH_INTERVAL_SECS
        except KeyboardInterrupt:
            return 0
        except Exception as exc:
            print(f"polling error: {type(exc).__name__}", file=sys.stderr)
            time.sleep(5)


def self_test() -> int:
    os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "123"
    state: dict[str, Any] = {"subscriptions": {}}
    assert "未授權" in handle_text(999, "/status", state)
    assert "999" in handle_text(999, "/id", state)
    assert "/subscribe" in handle_text(123, "/help", state)
    print("self-test ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="offline logic test")
    parser.add_argument("--dry-run", action="store_true",
                        help="query local API and print, no Telegram")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.dry_run:
        print(snapshot("")["summary"])
        return 0
    return run_bot()


if __name__ == "__main__":
    raise SystemExit(main())
