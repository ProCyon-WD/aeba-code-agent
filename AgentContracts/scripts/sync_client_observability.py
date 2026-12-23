"""Check or update the standalone consumers' W-D18 Rust DTO snapshots."""

import argparse
from pathlib import Path


def main():
    contracts = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--core", type=Path, default=contracts.parent / "CodeAgentCore")
    parser.add_argument("--tui", type=Path, default=contracts.parent / "AgentTUI")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()

    source = contracts / "crates/core-wire/src/client_observability.rs"
    consumers = [
        args.core / "crates/core/bootstrap-runtime/src/observability/ingress_wire.rs",
        args.tui / "crates/framework/tui-logging/src/capture_wire.rs",
    ]
    contents = source.read_text(encoding="utf-8")
    mismatches = []
    for consumer in consumers:
        if args.write:
            consumer.write_text(contents, encoding="utf-8", newline="\n")
        elif not consumer.is_file() or consumer.read_text(encoding="utf-8") != contents:
            mismatches.append(consumer)

    if mismatches:
        parser.exit(1, "\n".join(f"Out of sync: {path}" for path in mismatches) + "\n")


if __name__ == "__main__":
    main()
