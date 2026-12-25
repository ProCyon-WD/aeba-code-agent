"""Build the experiment only inside a fresh tools/workspace.py local copy."""

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
EXTRA = """
[dependencies.codeagent-plugin-permission]
path = "../permission"

[dependencies.tool-execution-contracts]
workspace = true

[dependencies.tempfile]
version = "3"

[[bin]]
name = "swechat-replay"
path = "src/swechat.rs"
"""


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--name", default="swechat-v2", help="a NEW local build name")
    p.add_argument(
        "--crates-io", action="store_true", help="skip the vendored mirror config in this copy"
    )
    args = p.parse_args()
    subprocess.run(
        [sys.executable, "-B", str(ROOT / "tools/workspace.py"), "--prepare", args.name],
        cwd=ROOT,
        check=True,
    )
    core = ROOT / ".local-build" / args.name / "AgentCore"
    aeba = core / "crates/core/plugins/agent-permissions-and-security/aeba"
    if args.crates_io:
        config = core / ".cargo/config.toml"
        if config.exists():
            config.rename(config.with_suffix(".toml.disabled"))
    shutil.copyfile(HERE / "swechat.rs", aeba / "src/swechat.rs")
    with (aeba / "Cargo.toml").open("a", encoding="utf-8") as f:
        f.write(EXTRA)
    env = os.environ.copy()
    env.setdefault("CARGO_PROFILE_DEV_DEBUG", "0")
    env.setdefault("CARGO_INCREMENTAL", "0")
    env["CARGO_TARGET_DIR"] = str(core / "target")
    subprocess.run(
        ["cargo", "build", "-p", "codeagent-plugin-aeba", "--bin", "swechat-replay"],
        cwd=core,
        env=env,
        check=True,
    )
    print(core / "target/debug/swechat-replay")


if __name__ == "__main__":
    main()
