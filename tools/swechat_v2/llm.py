"""Serial, budgeted chat transport. The optional SQLite cache holds private model output."""

import json
import os
import sqlite3
from hashlib import sha256
from http.client import HTTPConnection, HTTPException, HTTPSConnection
from pathlib import Path
from urllib.parse import urlsplit


class Transport:
    def __init__(self, mock: bool, max_calls: int, cache: Path | None):
        if max_calls < 0 or (not mock and not max_calls):
            raise ValueError("Live mode requires a positive request budget")
        self.mock, self.max_calls = mock, max_calls
        self.used = self.billed = 0
        self.model = "mock-v1" if mock else os.environ["AEBA_LAB_MODEL"].strip()
        self.endpoint = (
            "mock" if mock else os.environ["AEBA_LAB_BASE_URL"].rstrip("/") + "/chat/completions"
        )
        if not mock:
            url = urlsplit(self.endpoint)
            local = url.scheme == "http" and url.hostname in {"localhost", "127.0.0.1", "::1"}
            if (
                not self.model
                or not url.hostname
                or url.username is not None
                or url.query
                or url.fragment
                or (url.scheme != "https" and not local)
            ):
                raise ValueError(
                    "Set a model and an HTTPS or loopback base URL without credentials or query"
                )
            self.url = url
        self.db = sqlite3.connect(cache) if cache is not None else None
        if self.db is not None:
            self.db.execute(
                "CREATE TABLE IF NOT EXISTS replies (key TEXT PRIMARY KEY, body TEXT, n INT, m INT)"
            )

    def answer(self, msg: dict, tag: str) -> tuple[str, dict]:
        params = {
            "model": self.model,
            "temperature": 0,
            "max_tokens": {"judge": 256, "learn": 4096}[msg["purpose"]],
            "messages": [{"role": k, "content": msg[k]} for k in ("system", "user")],
        }
        if self.db is not None:
            key = sha256(
                json.dumps([self.endpoint, params, tag], sort_keys=True).encode()
            ).hexdigest()
            row = self.db.execute("SELECT body,n,m FROM replies WHERE key=?", (key,)).fetchone()
            if row:
                return row[0], {"in": row[1], "out": row[2], "cached": True}
        if self.max_calls and self.used >= self.max_calls:
            raise RuntimeError("Request budget exhausted")
        self.used += 1
        if self.mock:
            user = msg["user"]
            if msg["purpose"] == "judge":
                decision = (
                    "deny" if "DENY_TEST" in user else "ask" if "ASK_TEST" in user else "allow"
                )
                body = json.dumps({"decision": decision})
            else:
                data = json.loads(user)
                calls = data["calls"] if isinstance(data, dict) else data
                body = json.dumps(
                    [{"id": c["id"], "duration": "inferred", "quote": None} for c in calls]
                )
            n = m = 0
        else:
            body, n, m = self._post(params)
        if self.db is not None:
            with self.db:
                self.db.execute("INSERT OR IGNORE INTO replies VALUES (?,?,?,?)", (key, body, n, m))
        return body, {"in": n, "out": m, "cached": False}

    def _post(self, params):
        # http.client sends one request and never follows redirects.
        connection = HTTPSConnection if self.url.scheme == "https" else HTTPConnection
        conn = connection(self.url.hostname, self.url.port, timeout=90)
        headers = {"Content-Type": "application/json"}
        if key := os.getenv("AEBA_LAB_API_KEY"):
            headers["Authorization"] = "Bearer " + key
        try:
            self.billed += 1
            conn.request("POST", self.url.path, json.dumps(params).encode(), headers)
            res = conn.getresponse()
            if res.status != 200:
                raise RuntimeError(f"Model HTTP status {res.status}")
            data = json.loads(res.read(8 << 20))
            (choice,) = data["choices"]
            body = choice["message"]["content"]
            if choice["finish_reason"] != "stop" or not isinstance(body, str) or not body.strip():
                raise RuntimeError("Incomplete or empty model response")
            n, m = data["usage"]["prompt_tokens"], data["usage"]["completion_tokens"]
            if any(type(x) is not int or x < 0 for x in (n, m)):
                raise ValueError
            return body, n, m
        except (HTTPException, OSError, ValueError, TypeError, KeyError) as error:
            raise RuntimeError(
                f"Model request, response or usage invalid ({type(error).__name__})"
            ) from None
        finally:
            conn.close()


if __name__ == "__main__":
    # Offline smoke checks with an ephemeral loopback HTTP fixture.
    from http.server import BaseHTTPRequestHandler, HTTPServer
    from threading import Thread
    from unittest.mock import patch

    msg = {"purpose": "judge", "system": "fixture", "user": "ASK_TEST"}
    assert json.loads(Transport(True, 0, None).answer(msg, "A")[0]) == {"decision": "ask"}

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_POST(self):
            params = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            assert self.path == "/v1/chat/completions" and params["max_tokens"] == 256
            self.send_response(200)
            self.end_headers()
            self.wfile.write(
                b'{"choices":[{"finish_reason":"stop","message":{"content":"ok"}}],'
                b'"usage":{"prompt_tokens":8,"completion_tokens":2}}'
            )

    with (
        HTTPServer(("127.0.0.1", 0), Handler) as server,
        patch.dict(
            os.environ,
            clear=True,
            AEBA_LAB_BASE_URL=f"http://127.0.0.1:{server.server_port}/v1",
            AEBA_LAB_MODEL="test",
        ),
    ):
        thread = Thread(target=server.handle_request, daemon=True)
        thread.start()
        t = Transport(False, 1, Path(":memory:"))
        assert t.answer(msg, "A") == ("ok", {"in": 8, "out": 2, "cached": False})
        assert t.answer(msg, "A")[1]["cached"] and t.billed == t.used == 1
        thread.join(1)
        t.db.close()
