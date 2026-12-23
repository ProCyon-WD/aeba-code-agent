"""Check snapshot dependencies or prepare a new local build tree. Python 3.11+."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SOURCES = {
    "ssh://git@gitcode.com/rit-cac/CodeAgentContracts.git": "AgentContracts",
    "ssh://git@gitcode.com/rit-cac/CodeAgent-Cordis.git": "AgentCordis",
}
WORKSPACES = ("AgentCore", "AgentContracts", "AgentCordis")


def read(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def members(root: Path) -> dict:
    packages = {}
    entries = read(root / "Cargo.toml")["workspace"]["members"]
    for member in dict.fromkeys(entries):
        if entries.count(member) > 1:
            print(f"Repeated member in {root.name}: {member}")
        package = read(root / member / "Cargo.toml")["package"]
        name = package["name"]
        if name in packages:
            raise ValueError(f"Duplicate member in {root.name}: {name}")
        packages[name] = (member, package["version"])
    return packages


def local_manifests(root: Path) -> dict[str, str]:
    packages = {name: members(root / name) for name in WORKSPACES}
    print(", ".join(f"{k}: {len(v)} distinct explicit members" for k, v in packages.items()))
    catalog = json.loads((root / "AgentCore/contracts/core-plugins.json").read_bytes())["plugins"]
    for plugin in catalog:
        if not plugin["package"]:
            continue
        source = root / "AgentCore" / plugin["directory"] / "Cargo.toml"
        if read(source)["package"]["name"] != plugin["package"]:
            raise ValueError(f"Plugin directory mismatch: {plugin['plugin_id']}")
    print(f"Plugins: {sum(bool(i['package']) for i in catalog)}/{len(catalog)} with packages")
    result = {}
    for name in WORKSPACES:
        manifest = root / name / "Cargo.toml"
        original = read(manifest)
        contents = manifest.read_text(encoding="utf-8")
        locked = read(root / name / "Cargo.lock")["package"]
        edits = 0
        for alias, dep in original["workspace"].get("dependencies", {}).items():
            if not isinstance(dep, dict) or "git" not in dep:
                continue
            url = dep["git"]
            target = SOURCES[url]
            package = dep.get("package", alias)
            member, version = packages[target][package]
            if not any(item["name"] == package and item["version"] == version
                       and item.get("source", "").startswith(f"git+{url}#") for item in locked):
                raise ValueError(f"{name}: check lockfile and version of {package} {version}")
            if set(dep) & {"rev", "branch", "tag", "path"}:
                raise ValueError(f"Review pinned dependency before local use: {alias}")
            path = f"../{target}/{member}"
            # Only replace a known inline dependency. Keep aliases and feature flags.
            pattern = rf'^(\s*{re.escape(alias)}\s*=\s*\{{[^}}\n]*?)\bgit\s*=\s*"{re.escape(url)}"'
            contents, count = re.subn(pattern, rf'\g<1>path = "{path}"', contents, flags=re.M)
            if count != 1:
                raise ValueError(f"Unexpected manifest entry for {alias}")
            del dep["git"]
            dep["path"] = path
            edits += 1
        if tomllib.loads(contents) != original:
            raise ValueError(f"Unexpected manifest change in {name}")
        if edits:
            result[name] = contents
            print(f"{name}: {edits} local dependencies resolved by name and version")
    return result


def prepare(label: str, manifests: dict[str, str]) -> None:
    if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]{0,63}", label):
        raise ValueError("Use a short build name with letters, digits, '-' or '_'.")
    base = ROOT / ".local-build"
    if base.is_symlink() or not (ROOT / ".git").exists():
        raise ValueError("Use a Git checkout and a regular .local-build directory.")
    dest = base / label
    paths = subprocess.check_output(
        ["git", "ls-files", "--cached", "-z", "--", *WORKSPACES], cwd=ROOT
    ).split(b"\0")
    dest.mkdir(parents=True, exist_ok=False)
    for raw in paths:
        if not raw:
            continue
        relative = Path(os.fsdecode(raw))
        source = ROOT / relative
        if source.is_symlink() or not source.resolve().is_relative_to(ROOT / relative.parts[0]):
            raise ValueError(f"Review symlink before copying: {relative}")
        output = dest / relative
        output.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, output)
    for name, contents in manifests.items():
        (dest / name / "Cargo.toml").write_text(contents, encoding="utf-8")
    print(f"Prepared {dest / 'AgentCore'}. Cargo resolution and compilation are still required.")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prepare", metavar="NAME", help="Copy tracked sources into .local-build/NAME")
    args = parser.parse_args()
    try:
        manifests = local_manifests(ROOT)
        if args.prepare is not None:
            prepare(args.prepare, manifests)
    except (KeyError, ValueError, OSError, subprocess.CalledProcessError) as err:
        parser.error(str(err))


if __name__ == "__main__":
    main()
