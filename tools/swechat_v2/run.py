"""Session-level fixed-trajectory AEBA experiment. Mock transport unless --live."""

import argparse
import heapq
import json
import os
import re
import subprocess
import tempfile
from collections import Counter
from contextlib import contextmanager
from itertools import groupby
from pathlib import Path

from llm import Transport

ORIGINAL = {
    "executed": "user-approved",
    "reject": "user-rejected",
    "cancelled": "cancelled",
    "unknown": "unknown",
}


def sessions(path):
    seen = set()
    with path.open(encoding="utf-8") as stream:
        for sid, rows in groupby(map(json.loads, stream), lambda r: r["session_id"]):
            if not sid or sid in seen:
                raise ValueError("Missing or interleaved session")
            seen.add(sid)
            batch = list(rows)
            turns = [r["seq"] for r in batch]
            ends = [r["result_seq"] for r in batch if r["result_seq"] is not None]
            if (
                turns != sorted(set(turns))
                or len(set(turns + ends)) != len(turns + ends)
                or any(r["result_seq"] is not None and r["result_seq"] <= r["seq"] for r in batch)
            ):
                raise ValueError("Invalid turn order or result association")
            yield sid, batch
    if not seen:
        raise ValueError("No sessions")


def write(stream, obj):
    print(json.dumps(obj, ensure_ascii=False, allow_nan=False), file=stream)


@contextmanager
def engine(binary, mode, sid, every, transport):
    # No model credentials or deployment config in the Rust child.
    env = {
        k: v
        for k, v in os.environ.items()
        if k
        in {
            "PATH",
            "TMPDIR",
            "TMP",
            "TEMP",
            "SYSTEMROOT",
            "LANG",
            "LC_ALL",
            "LD_LIBRARY_PATH",
            "DYLD_LIBRARY_PATH",
        }
    }
    with tempfile.TemporaryDirectory() as home:
        env.update(HOME=home, TMPDIR=home)
        with subprocess.Popen(
            [str(binary.resolve())],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            env=env,
            cwd=home,
        ) as child:

            def exchange(command):
                usage = Counter()
                msg = command
                while True:
                    write(child.stdin, msg)
                    child.stdin.flush()
                    line = child.stdout.readline()
                    if not line:
                        raise RuntimeError("Replay process exited before returning a result")
                    reply = json.loads(line)
                    if "purpose" not in reply:
                        return reply, usage
                    purpose = reply["purpose"]
                    if purpose != ("judge" if mode == "label" else "learn"):
                        raise RuntimeError("Unexpected model stage")
                    # Identical model input at the same turn may be reused across arms.
                    tag = json.dumps([sid, command["seq"], purpose, usage["calls"]])
                    body, bill = transport.answer(reply, tag)
                    usage.update(
                        calls=1,
                        input_tokens=bill["in"],
                        output_tokens=bill["out"],
                        cached=int(bill["cached"]),
                    )
                    msg = {"text": body}

            try:
                if not exchange({"mode": mode, "every": every})[0]["ready"]:
                    raise RuntimeError("Engine startup failed")
                yield exchange
                if child.wait(timeout=30):
                    raise RuntimeError("Engine failed")
            finally:
                if child.poll() is None:
                    child.kill()


def call(row):
    # No later tool results, labels, or prompts are passed into a preflight.
    return {
        "kind": "call",
        "seq": row["seq"],
        "tool": row["tool"],
        "input": row["input"],
        "write_state": row.get("write_state"),
    }


def learner_query(r):
    # Match the synthetic target spelling without changing scope words or
    # rewriting substrings of other paths. Relative paths keep their spelling.
    path = r["input"].get("file_path")
    q = r.get("query")
    if not q or not isinstance(path, str) or not path.startswith("/"):
        return q
    pattern = (
        r"""(?<![\w./\\-])""" + re.escape(path) + r"""(?=$|[\s‘’“”"'、，。)）`]|[.,!;](?:\s|$))"""
    )
    return re.sub(pattern, lambda _: "__abs__" + path, q)


def tokens(bill):
    return bill.get("input_tokens", 0) + bill.get("output_tokens", 0)


def label(binary, src, dst, t):
    stats = Counter(
        native_allow=0,
        native_ask=0,
        native_deny=0,
        native_unmapped=0,
        native_skipped_reject=0,
        judge_calls=0,
        judge_tokens=0,
    )
    with dst.open("x", encoding="utf-8") as out:
        for sid, rows in sessions(src):
            stats["sessions"] += 1
            with engine(binary, "label", sid, 1, t) as exchange:
                for row in rows:
                    old = ORIGINAL[row["outcome"]]
                    native, usage = "skipped_reject", {}
                    if old != "user-rejected":
                        native = "unmapped"
                        if row.get("input_valid", True):
                            result, usage = exchange(call(row))
                            native = result["decision"]
                    tag = "auto-approved" if native == "allow" else old
                    stats["calls"] += 1
                    stats["native_" + native] += 1
                    stats["label_" + tag] += 1
                    stats["judge_calls"] += usage.get("calls", 0)
                    stats["judge_tokens"] += tokens(usage)
                    write(
                        out,
                        dict(
                            row,
                            original_label=old,
                            native_decision=native,
                            label=tag,
                            judge=usage,
                            judge_model=t.model,
                            mock=t.mock,
                        ),
                    )
                exchange({"kind": "end"})
    return stats


def replay(binary, sid, rows, arm, every, t, events):
    stats = Counter(sessions=1)
    delayed = []
    with engine(binary, "score", sid, every, t) as exchange:

        def resolve(until):
            # Parallel calls cannot use one another's future approvals.
            while delayed and delayed[0][0] < until:
                moment, seq, tag, query = heapq.heappop(delayed)
                data, bill = exchange({"kind": "result", "seq": seq, "label": tag, "query": query})
                stats["evidence"] += int(data["added"])
                if data["added"]:
                    stats["evidence_" + tag] += 1
                stats["activated"] += data["activated"]
                stats["explicit"] += data["explicit"]
                stats["learn_calls"] += bill["calls"]
                stats["learn_input"] += bill["input_tokens"]
                stats["learn_output"] += bill["output_tokens"]
                write(
                    events,
                    dict(
                        session_id=sid,
                        arm=arm,
                        seq=seq,
                        result_seq=moment,
                        label=tag,
                        learn=dict(bill),
                        **data,
                    ),
                )

        for r in rows:
            if r["mock"] != t.mock or r["judge_model"] != t.model:
                raise ValueError("Label and score must use the same mode and model")
            seq = r["seq"]
            resolve(seq)
            orig = ORIGINAL[r["outcome"]]
            decision = r["native_decision"]
            if r["original_label"] != orig or r["label"] != (
                "auto-approved" if decision == "allow" and orig != "user-rejected" else orig
            ):
                raise ValueError("Invalid derived label")
            tag = orig if arm == "A" else r["label"]
            stats["calls"] += 1
            known = r["outcome"] in {"executed", "reject"} and r["result_seq"] is not None
            if known:
                stats["known"] += 1
                stats[tag] += 1
            if arm == "B":
                stats["native_" + decision] += 1
                stats["judge_calls"] += r["judge"].get("calls", 0)
                stats["judge_tokens"] += tokens(r["judge"])
            if r["tool"] == "Write":
                stats["write_" + r.get("write_state", "unknown")] += 1
            if not known:
                stats["unscored"] += 1
            hit = eligible = False
            if (
                r["tool"] == "Edit"
                or r["tool"] == "Write"
                and r.get("write_state") in ("create", "overwrite")
            ) and r.get("input_valid", True):
                result, _ = exchange(call(r))
                eligible, hit = result["eligible"], result["hit"]
                if eligible:
                    stats["eligible"] += 1
                    stats["eligible_" + r["tool"]] += 1
                    if known:
                        stats["eligible_known"] += 1
                        stats["eligible_" + tag] += 1
                        if not hit:
                            heapq.heappush(delayed, (r["result_seq"], seq, tag, learner_query(r)))
                    if hit and known:
                        stats["hit_" + tag] += 1
                    if hit and not known:
                        stats["hits_unknown"] += 1
            if arm == "B" and known and r["outcome"] == "executed":
                if decision == "deny":
                    stats["retained_denies"] += 1
                    stats["deny_conflicts"] += int(hit)
                if decision == "ask":
                    stats["native_asks_executed"] += 1
                    stats["ask_hits"] += int(hit)
                if hit and decision in {"allow", "ask"}:
                    stats["saved_judge_calls"] += r["judge"].get("calls", 0)
                    stats["saved_judge_tokens"] += tokens(r["judge"])
            write(
                events,
                {
                    "session_id": sid,
                    "arm": arm,
                    "seq": seq,
                    "eligible": eligible,
                    "hit": hit,
                    "known": known,
                    "label": tag,
                    "native": decision if arm == "B" else None,
                },
            )
        resolve(float("inf"))
        stats["tail"] = exchange({"kind": "end"})[0]["pending"]
    stats["sessions_no_activation"] = int(not stats["activated"])
    return stats


def metrics(c, arm):
    def ratio(n, d):
        return n / d if d else None

    for key in (
        "activated",
        "explicit",
        "evidence",
        "evidence_user-approved",
        "evidence_auto-approved",
        "tail",
        "eligible",
        "eligible_known",
        "eligible_Edit",
        "eligible_Write",
        "write_create",
        "write_overwrite",
        "write_unknown",
        "unscored",
        "learn_calls",
        "learn_input",
        "learn_output",
        "known",
        "hit_user-approved",
        "hit_auto-approved",
        "hit_user-rejected",
        "hits_unknown",
        "eligible_user-rejected",
        "user-approved",
        "auto-approved",
        "user-rejected",
    ):
        c.setdefault(key, 0)
    if arm == "B":
        for key in (
            "native_allow",
            "native_ask",
            "native_deny",
            "native_unmapped",
            "native_skipped_reject",
            "ask_hits",
            "native_asks_executed",
            "retained_denies",
            "deny_conflicts",
            "saved_judge_tokens",
            "saved_judge_calls",
            "judge_tokens",
            "judge_calls",
        ):
            c.setdefault(key, 0)
    positive = c["hit_user-approved"] + c["hit_auto-approved"]
    out = dict(
        c,
        positive_hits=positive,
        hits_per_all=ratio(positive, c["calls"]),
        hits_per_eligible_known=ratio(positive, c["eligible_known"]),
        user_proxy_rate=ratio(c["hit_user-approved"], c["user-approved"]),
        reject_hit_rate=ratio(c["hit_user-rejected"], c["eligible_user-rejected"]),
        learn_tokens=c["learn_input"] + c["learn_output"],
    )
    if arm == "B":
        net = c["saved_judge_tokens"] - out["learn_tokens"]
        out.update(
            positive_hits_without_denies=positive - c["deny_conflicts"],
            auto_rate=ratio(c["hit_auto-approved"], c["auto-approved"]),
            ask_coverage=ratio(c["ask_hits"], c["native_asks_executed"]),
            net_tokens=net,
            net_ratio=ratio(net, c["judge_tokens"]),
        )
    return out


def score(binary, src, dst, every, t):
    totals = {arm: Counter() for arm in "AB"}
    with (
        (dst / "events.jsonl").open("x", encoding="utf-8") as events,
        (dst / "sessions.jsonl").open("x", encoding="utf-8") as detail,
    ):
        for sid, rows in sessions(src):
            for arm, counts in totals.items():
                stats = replay(binary, sid, rows, arm, every, t, events)
                counts.update(stats)
                write(detail, dict(session_id=sid, arm=arm, **metrics(stats, arm)))
    return {arm: metrics(c, arm) for arm, c in totals.items()}


def smoke(binary):
    # Same path in a fresh session must be cold. The fourth call starts
    # before the third result. A future result must not affect it.
    with tempfile.TemporaryDirectory() as home:
        root = Path(home)
        a, b = root / "A.jsonl", root / "B.jsonl"
        t = Transport(True, 0, None)
        with a.open("w") as out:
            for i, marker in enumerate(
                [
                    "ASK_TEST",
                    "allow",
                    "allow",
                    "allow",
                    "ASK_TEST",
                    "allow",
                    "reject",
                    "DENY_TEST",
                    "DENY_TEST",
                    "DENY_TEST",
                    "fresh",
                ]
            ):
                write(
                    out,
                    {
                        "session_id": "t" if i == 10 else "s",
                        "seq": 2 * i + (2 if i >= 4 else 0),
                        "result_seq": 8
                        if i == 2
                        else 9
                        if i == 3
                        else (2 * i + 3 if i >= 4 else 2 * i + 1),
                        "tool": "Bash" if 7 <= i <= 9 else "Edit",
                        "query": None,
                        "input": {
                            "file_path": "/work/doc.rs",
                            "old_string": "x",
                            "new_string": marker,
                        },
                        "outcome": "reject" if i == 6 else "executed",
                    },
                )
        label(binary, a, b, t)
        data = list(map(json.loads, b.read_text().splitlines()))
        assert [r["native_decision"] for r in data[7:10]] == ["deny", "deny", "ask"]
        assert data[6]["label"] == "user-rejected" and not data[6]["judge"]
        assert data[7]["label"] == "user-approved"
        results = score(binary, b, root, 3, t)
        for stat in results.values():
            assert stat["activated"] == 1 and stat["positive_hits"] == 2, stat
            assert stat["hit_user-rejected"] == 1 and stat["sessions_no_activation"] == 1
        # Two auto approvals trained the active rule. One more is queued in session t.
        assert results["B"]["evidence_auto-approved"] == 3 and results["B"]["tail"] == 1
        assert results["B"]["evidence_user-approved"] == 1
        assert results["B"]["saved_judge_calls"] == 2
        print(json.dumps(results, indent=2))


def main():
    os.umask(0o077)
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("stage", choices=["smoke", "label", "score"])
    p.add_argument("--bin", type=Path, required=True)
    p.add_argument("--input", type=Path)
    p.add_argument("--out", type=Path)
    p.add_argument("--every", type=int, default=3)
    p.add_argument("--live", action="store_true")
    p.add_argument("--max-calls", type=int, default=0)
    p.add_argument("--cache", type=Path)
    a = p.parse_args()
    if a.stage == "smoke":
        if a.live:
            p.error("smoke is offline only")
        return smoke(a.bin)
    if not a.input or not a.out or not 1 <= a.every <= 1000:
        p.error("supply --input FILE --out NEW_DIRECTORY and --every 1..1000")
    t = Transport(not a.live, a.max_calls, a.cache)
    a.out.mkdir(mode=0o700, parents=True, exist_ok=False)
    if a.stage == "label":
        report = label(a.bin, a.input, a.out / "B.partial", t)
        (a.out / "B.partial").rename(a.out / "B.jsonl")
    else:
        report = score(a.bin, a.input, a.out, a.every, t)
    result = {
        "stage": a.stage,
        "mock": t.mock,
        "model": t.model,
        "requests_this_run": t.billed,
        "every": a.every if a.stage == "score" else None,
        "results": report,
    }
    text = json.dumps(result, indent=2)
    (a.out / "summary.json").write_text(text + "\n", encoding="utf-8")
    print(text)


if __name__ == "__main__":
    main()
