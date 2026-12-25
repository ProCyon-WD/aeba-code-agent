"""Local SWE-chat v2 (df393df) main-agent calls. Never run transcript commands."""

import argparse
import json
import os
import re
import tempfile
from collections import Counter, defaultdict
from itertools import groupby
from pathlib import Path

import duckdb

# Positive evidence includes some failed executions. Opaque output stays unknown.
EXECUTION = {
    "Edit": r"The file .+ has been updated successfully\b|File edited successfully\b",
    "Write": r"File created successfully at:|The file .+ has been updated successfully\b",
    "Read": r"\d+\s*[→\t]|File is empty\b",
    "Bash": r"Exit code:?\s+-?\d+\b|Command running in background with ID\b|"
    r"Traceback \(most recent call last\):|.+: (?:command not found|"
    r"No such file or directory|Permission denied)\b",
    "Grep": r"Found \d+ files?\b|No matches found\b",
    "Glob": r"No files found\b",
}


def outcome(tool, text):
    # Anchored transcript proxies. An interrupted tool can also emit a rejection.
    s = (text or "").strip().removeprefix("<tool_use_error>").strip()
    s = s.removesuffix("</tool_use_error>").strip().replace("’", "'")
    if s.startswith("The user doesn't want to proceed with this tool use.") or s in {
        "User rejected tool use",
        "User rejected tool use.",
    }:
        return "reject"
    if s.startswith(
        (
            "The user doesn't want to take this action right now.",
            "[Request interrupted by user",
            "Sibling tool call errored",
        )
    ) or re.match(
        r"(?i)^(?:(?:tool (?:use|call|execution)|request|operation) (?:was )?)?"
        r"(?:cancelled|canceled|interrupted|aborted)\b",
        s,
    ):
        return "cancelled"
    if tool in ("Read", "Edit", "Write") and re.match(
        r"(?:Error: )?(?:File does not exist\.|ENOENT:|EACCES:|EISDIR:|"
        r"String to replace not found in file\.)",
        s,
    ):
        return "executed"
    return "executed" if tool in EXECUTION and re.match(EXECUTION[tool], s) else "unknown"


def session_calls(sid, events, infer_writes=False):
    calls, results, counts = [], defaultdict(list), Counter()
    previous, query = -1, None
    for _, seq, kind, cid, name, raw, text in events:
        if seq is None or seq <= previous:
            raise ValueError("Expected unique, nonnegative turn_number in each session")
        previous = seq
        if kind == "tool_use":
            try:
                args = json.loads(raw or "null")
            except ValueError:
                args = None
            counts[cid] += 1
            calls.append(
                (
                    cid,
                    {
                        "session_id": sid,
                        "seq": seq,
                        "result_seq": None,
                        "tool": name or "",
                        "input": args if isinstance(args, dict) else {},
                        "input_valid": isinstance(args, dict),
                        "outcome": "unknown",
                        "query": query,
                    },
                )
            )
        elif kind == "tool_result":
            results[cid].append((seq, name, text))
        else:
            # Any prompt replaces the previous one. Metadata boundaries reset it.
            q = (text or "").strip()
            query = None
            if (
                q
                and "<" not in q
                and not q.startswith(("[", "/", "This session is being continued"))
            ):
                query = text
    # Optional, causal approximation. Only use the immediately preceding
    # same-file observation once all preceding calls have finished.
    prior = None
    busy_until = -1
    for cid, call in calls:
        path = call["input"].get("file_path")
        if (
            infer_writes
            and call["tool"] == "Write"
            and prior
            and path
            and path == prior[0]
            and busy_until < call["seq"]
        ):
            call["write_state"], call["state_turn"] = prior[1:]
        concurrent = busy_until >= call["seq"]
        prior = None
        if (cid or "").strip() and counts[cid] == 1 and len(results[cid]) == 1:
            seq, name, text = results[cid][0]
            if seq > call["seq"] and (not name or name == call["tool"]):
                call.update(result_seq=seq, outcome=outcome(call["tool"], text))
                if path and not concurrent and call["outcome"] == "executed":
                    value = (text or "").strip().removeprefix("<tool_use_error>").strip()
                    if call["tool"] == "Read" and re.match(
                        r"(?:Error: )?File does not exist\.", value
                    ):
                        prior = (path, "create", seq)
                    elif call["tool"] in ("Edit", "Write", "Read") and re.match(
                        EXECUTION[call["tool"]], value
                    ):
                        prior = (path, "overwrite", seq)
        busy_until = max(
            busy_until, call["result_seq"] if call["result_seq"] is not None else float("inf")
        )
        yield call


def prepare(data, out, limit=10, seed=42, include_query=False, infer_writes=False):
    stats = Counter(executed=0, reject=0, unknown=0, cancelled=0)
    with duckdb.connect(config={"threads": 2, "memory_limit": "2GB"}) as db:
        for table in ("sessions", "conversations"):
            source = data / (table + ".parquet")
            if out.resolve() == source.resolve():
                raise ValueError("--out would replace an input file")
            db.read_parquet(str(source)).create_view(table)
        db.execute(
            """
            CREATE TEMP TABLE selected AS
            SELECT session_id FROM sessions
            WHERE regexp_replace(lower(agent), '[^a-z]', '', 'g') = 'claudecode'
              AND NOT coalesce(compact_transcript_delta_only, false)
              AND session_id IN (SELECT session_id FROM conversations WHERE turn_type='tool_use')
            ORDER BY sha256(? || ':' || session_id), session_id LIMIT ?
        """,
            [str(seed), limit or None],
        )
        rows = db.execute(
            """
            SELECT session_id, turn_number, turn_type, tool_call_id, tool_name, tool_input_json,
                   CASE WHEN turn_type='tool_result' THEN left(content, 512)
                        WHEN ? AND turn_type='user_prompt' AND role='user'
                             AND is_conversational AND NOT is_continuation THEN content END
            FROM conversations SEMI JOIN selected USING (session_id)
            WHERE turn_type IN ('tool_use','tool_result')
               OR (? AND turn_type IN ('user_prompt','system_injected','summary',
                                       'queue_operation','system_event'))
            ORDER BY session_id, turn_number
        """,
            [include_query, include_query],
        )
        stream = (row for batch in iter(lambda: rows.fetchmany(512), []) for row in batch)
        with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
            path = Path(tmp) / "calls.jsonl"
            with path.open("w", encoding="utf-8") as f:
                for sid, events in groupby(stream, key=lambda x: x[0]):
                    stats["sessions"] += 1
                    for call in session_calls(sid, events, infer_writes):
                        stats["calls"] += 1
                        stats[call["outcome"]] += 1
                        if call["tool"] == "Write":
                            stats["write_" + call.get("write_state", "unknown")] += 1
                        if call["tool"] == "Edit":
                            stats["edits"] += 1
                        stats["invalid_input"] += not call["input_valid"]
                        stats["with_query"] += call["query"] is not None
                        print(json.dumps(call, allow_nan=False), file=f)
            if not stats["calls"]:
                raise ValueError("No Claude Code tool calls. Check the local v2 tables.")
            path.chmod(0o600)
            path.replace(out)
    return dict(stats)


def self_test():
    with tempfile.TemporaryDirectory() as tmp:
        data = Path(tmp)
        out = data / "calls.jsonl"
        with duckdb.connect() as db:
            db.execute("""CREATE TABLE sessions AS SELECT * FROM (VALUES
                ('a','Claude Code',false), ('b','claude-code',false),
                ('c','Claude Code',true), ('d','Codex',false)
            ) AS t(session_id,agent,compact_transcript_delta_only)""")
            db.execute("""CREATE TABLE conversations(session_id VARCHAR, turn_number INT,
                turn_type VARCHAR, tool_call_id VARCHAR, tool_name VARCHAR, tool_input_json VARCHAR,
                content VARCHAR, role VARCHAR, is_conversational BOOLEAN, is_continuation BOOLEAN)""")
            call, result, prompt = "tool_use", "tool_result", "user_prompt"
            events = [
                ("a", 0, prompt, None, None, "Please test"),
                ("a", 1, call, "x", "Bash", None),
                ("a", 2, call, "y", "Edit", None),
                ("a", 3, result, "y", None, "The file /p has been updated successfully."),
                ("a", 4, result, "x", None, "Exit code 1\nprivate result"),
                ("a", 5, "summary", None, None, "summary"),
                ("a", 6, call, "z", "Read", None),
                ("a", 7, result, "z", None, "The user doesn't want to take this action right now."),
                ("a", 8, call, "m", "Other", None),
                ("a", 9, call, "u", "Edit", None),
                ("a", 10, result, "u", None, "  "),
                ("a", 11, call, "v", "Edit", None),
                ("a", 12, result, "v", None, "User rejected tool use"),
                ("a", 13, result, "v", None, "User rejected tool use"),
                ("a", 14, call, "w", "Edit", None),
                ("a", 15, call, "w", "Edit", None),
                ("a", 16, result, "w", None, "User rejected tool use"),
                ("b", 0, call, "x", "Bash", None),
                ("b", 1, result, "x", None, "The user doesn't want to proceed with this tool use."),
                ("c", 0, call, "x", "Read", None),
                ("d", 0, call, "x", "Read", None),
            ]
            db.executemany(
                "INSERT INTO conversations VALUES (?,?,?,?,?,?,?,?,?,?)",
                [
                    (
                        sid,
                        seq,
                        kind,
                        cid,
                        name,
                        '{"file_path":"/p"}' if kind == call else None,
                        text,
                        "user",
                        kind == prompt,
                        False,
                    )
                    for sid, seq, kind, cid, name, text in reversed(events)
                ],
            )
            for table in ("sessions", "conversations"):
                db.table(table).write_parquet(str(data / (table + ".parquet")))
        stats = prepare(data, out, limit=0, include_query=True)
        records = [json.loads(line) for line in out.read_text().splitlines()]
        assert (stats["sessions"], stats["calls"], stats["with_query"]) == (2, 9, 2)
        assert [(r["outcome"], r["result_seq"]) for r in records] == [
            ("executed", 4),
            ("executed", 3),
            ("cancelled", 7),
            ("unknown", None),
            ("unknown", 10),
            ("unknown", None),
            ("unknown", None),
            ("unknown", None),
            ("reject", 1),
        ]
        assert records[1]["input"] == {"file_path": "/p"} and records[0]["query"] == "Please test"
        assert "private result" not in out.read_text()
        assert prepare(data, out, 1)["sessions"] == 1
        first = out.read_bytes()
        prepare(data, out, 1)
        assert out.read_bytes() == first and b"Please test" not in first

        def pair(outcome_turn, reply):
            raw = '{"file_path":"f"}'
            events = [
                ("a", 0, call, "r", "Read", raw, None),
                ("a", outcome_turn, result, "r", None, None, reply),
                ("a", 2, call, "w", "Write", raw, None),
                ("a", 4, result, "w", None, None, "File created successfully at: f"),
            ]
            return list(session_calls("a", sorted(events), True))[1].get("write_state")

        assert pair(1, "File does not exist.") == "create"
        assert pair(1, "1→hello") == "overwrite"
        assert pair(3, "1→hello") is None
        print("prepare self-test passed")


if __name__ == "__main__":
    os.umask(0o077)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--data", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--limit", type=int, default=10, help="sessions, 0 = all")
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--include-query", action="store_true")
    parser.add_argument("--infer-writes", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    elif args.data is None or args.out is None or args.limit < 0:
        parser.error("supply --data DIR --out PATH and a nonnegative --limit")
    elif args.out.exists():
        parser.error("--out must be a new file")
    else:
        print(
            json.dumps(
                prepare(
                    args.data,
                    args.out,
                    args.limit,
                    args.seed,
                    args.include_query,
                    args.infer_writes,
                )
            )
        )
