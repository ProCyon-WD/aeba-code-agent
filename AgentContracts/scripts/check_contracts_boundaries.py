"""Verify the AgentContracts repository against AgentDesign §2.5 boundary rules.

Authority: AgentDesign arch_spec/4+1视图/CodeAgent-code-view.md §2.5/§7 and
AgentContracts/AGENTS.md 仓库边界. Runs inside the contracts workspace; the
design root is discovered beside the checkout or via CODEAGENT_DESIGN_ROOT.

Rules:
- contracts-declarations: crates follow the reviewed naming/layout; business
  plugin contracts must not enter this repository.
- contracts-no-core: no dependency on any AgentCore crate (path or git).
- contracts-leaf: agent-core-spec is framework/database/product free.
- contracts-core-contracts: core-contracts depends only on core-domain-events,
  agent-core-spec and third-party crates.
- contracts-core-wire: core-wire does not depend on other repo crates.
- contracts-services: services modules only use cordis-rs, core-contracts and
  third-party crates.
- design-authority: the referenced design pages exist and contain the clauses.

Exit codes: 0 = compliant, 1 = violation, 2 = source error.
"""

import argparse
import json
import os
from pathlib import Path
import re
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]

# §2.5: 契约仓只收录 Agent 核心插件与公共能力的声明。按受审契约单元白名单核对，
# 新增单元须明确归属并登记；业务/扩展插件契约（Core 维护）不得进入。
REVIEWED_CONTRACT_UNITS = {
    "agent-core-spec", "core-contracts", "core-domain-events", "core-proto",
    "core-wire", "boundary-wire",
    "agent-runtime-contracts", "authorization-and-approval-contracts",
    "background-jobs-contracts", "configuration-and-feature-flags-contracts",
    "context-management-contracts", "environment-management-contracts",
    "fs-contracts", "identity-and-credentials-contracts",
    "lightweight-memory-monitor-contracts", "model-access-contracts",
    "observability-service-contracts", "plugin-framework-contracts",
    "sdk-integration-contracts", "session-controller-contracts",
    "storage-contracts", "task-jobs-contracts", "tool-execution-contracts",
}
# 最小基线 §4: 纯协议排除框架、传输、数据库与产品依赖。
SPEC_BANNED = re.compile(r"^(cordis|axum|tonic|hyper|rusqlite|sqlx|reqwest|tree-sitter)")
CORE_CONTRACTS_ALLOWED_LOCAL = {"core-domain-events", "agent-core-spec"}
SERVICES_ALLOWED_LOCAL = {"core-contracts", "core-domain-events", "agent-core-spec"}

DESIGN_PAGES = (
    ("arch_spec/最小AgentCore目标架构基线.md", ("agent-core-kernel", "A-CORE-01")),
    ("arch_spec/4+1视图/CodeAgent-code-view.md", ("依赖方向与边界", "AgentContracts")),
)


def design_root():
    env = os.environ.get("CODEAGENT_DESIGN_ROOT")
    if env:
        return Path(env)
    for name in ("AgentDesign", "CodeAgentDesign"):
        sibling = ROOT.parent / name
        if sibling.is_dir():
            return sibling
    return None


def manifest_of(crate):
    return tomllib.loads((ROOT / "crates" / crate / "Cargo.toml").read_text(encoding="utf-8-sig"))


def dependency_entries(manifest):
    for table in [manifest, *manifest.get("target", {}).values()]:
        if isinstance(table, dict):
            for section in ("dependencies", "build-dependencies", "build_dependencies"):
                yield from table.get(section, {}).items()


def workspace_inherited():
    return tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8-sig"))["workspace"].get("dependencies", {})


def check():
    findings = []

    def add(rule, message):
        findings.append({"rule": rule, "message": message})

    crates = sorted(p.name for p in (ROOT / "crates").iterdir() if (p / "Cargo.toml").is_file())
    inherited = workspace_inherited()
    for crate in crates:
        if crate not in REVIEWED_CONTRACT_UNITS:
            add("contracts-declarations",
                f"{crate}: not a reviewed contract unit; business/extension contracts belong in Core, "
                f"new units must be registered with explicit ownership")
        manifest = manifest_of(crate)
        for name, dependency in dependency_entries(manifest):
            base = ROOT / "crates" / crate
            if isinstance(dependency, dict) and dependency.get("workspace"):
                dependency = inherited.get(name, {})
                base = ROOT  # 继承依赖按 workspace 根解析路径
            if not isinstance(dependency, dict):
                dependency = {}
            actual = dependency.get("package", name)
            git = dependency.get("git", "")
            if "AgentCore" in git or "CodeAgentCore" in git:
                add("contracts-no-core", f"{crate}: git dependency {name} points at AgentCore")
            if "path" in dependency:
                target = (base / dependency["path"]).resolve()
                if not target.is_relative_to(ROOT):
                    add("contracts-no-core", f"{crate}: path dependency {name} leaves the contracts workspace")
            if crate == "agent-core-spec" and SPEC_BANNED.match(actual):
                add("contracts-leaf", f"agent-core-spec: banned dependency {actual} (key {name})")
            if crate == "core-contracts" and "path" in dependency:
                local = Path(dependency["path"]).name
                if local not in CORE_CONTRACTS_ALLOWED_LOCAL:
                    add("contracts-core-contracts", f"core-contracts: local dependency {local} outside the reviewed leaf set")
            if crate == "core-wire" and ("path" in dependency or "AgentContracts" in git):
                add("contracts-core-wire", f"core-wire: depends on repo crate {name}")

    # services 模块只依赖 cordis-rs、core-contracts 与第三方 crate（AGENTS.md 服务边界）。
    # 按 services 源码的实际引用判定：覆盖 use 与限定路径/类型别名/重导出，
    # 按 Cargo 包来源区分第三方与本仓单元，两种模块布局（services/ 目录与 services.rs）都扫。
    local_unit_ns = {c.replace("-", "_") for c in crates}
    allowed_ns = {n.replace("-", "_") for n in
                  SERVICES_ALLOWED_LOCAL | {"cordis-rs", "cordis-plugin-sdk"}}
    # 第三方：从各 crate 依赖表收集非本仓、非 cordis 的包名（含别名还原）。
    third_party = set()
    for crate in crates:
        for name, dep in dependency_entries(manifest_of(crate)):
            if isinstance(dep, dict) and dep.get("workspace"):
                dep = inherited.get(name, {})
            if not isinstance(dep, dict):
                dep = {}
            if "path" in dep or "AgentContracts" in dep.get("git", ""):
                continue
            pkg = dep.get("package", name)
            if pkg.replace("-", "_") not in local_unit_ns and not pkg.startswith("cordis"):
                third_party.add(pkg.replace("-", "_"))
    builtin = {"crate", "std", "core", "self", "super", "alloc"}
    # 引用根标识符：use 路径、限定路径 Type::、类型别名 RHS。
    ref_pattern = re.compile(
        r"(?:^|[^\w:])(?:use\s+|pub\s+use\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*::", re.MULTILINE)
    mod_pattern = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;", re.MULTILINE)
    for crate in crates:
        src = ROOT / "crates" / crate / "src"
        services_dir = src / "services"
        services_file = src / "services.rs"
        sources = []
        if services_dir.is_dir():
            sources += sorted(services_dir.rglob("*.rs"))
        if services_file.is_file():
            sources.append(services_file)
        for source in sources:
            text = source.read_text(encoding="utf-8-sig")
            text = re.sub(r"//[^\n]*", "", text)
            local_mods = set(mod_pattern.findall(text))
            used = set(ref_pattern.findall(text))
            foreign = used - allowed_ns - local_mods - third_party - builtin
            # 只保留确属本仓其他单元的引用（跨单元），其余忽略
            for namespace in sorted(foreign & local_unit_ns):
                rel = source.relative_to(ROOT).as_posix()
                if (rel, namespace) in SERVICES_EXCEPTIONS:
                    continue
                add("contracts-services",
                    f"{rel}: services module references {namespace}; only cordis-rs/core-contracts allowed")

    # 例外必须仍然对应真实差距；差距消除后不删登记同样阻断。
    live_pairs = set()
    for rel, namespace in SERVICES_EXCEPTIONS:
        source = ROOT / rel
        if source.is_file() and namespace in set(ref_pattern.findall(
                source.read_text(encoding="utf-8-sig"))):
            live_pairs.add((rel, namespace))
    for rel, namespace in sorted(SERVICES_EXCEPTIONS - live_pairs):
        add("stale-exception", f"{rel}: registered services gap for {namespace} no longer exists; remove it")

    design = design_root()
    if design is None:
        # CI 节点通常没有设计仓检出：提示并跳过，联仓节点仍强校验。
        print("design-authority: AgentDesign checkout not found; skipped (set CODEAGENT_DESIGN_ROOT to enforce)")
    else:
        for page, needles in DESIGN_PAGES:
            path = design / page
            if not path.is_file():
                add("design-authority", f"design page missing: {page}")
                continue
            text = path.read_text(encoding="utf-8")
            for needle in needles:
                if needle not in text:
                    add("design-authority", f"{page}: reviewed clause '{needle}' not found")
    return findings


# §2.5 services 边界的迁移期例外：跨单元类型待下沉 core-contracts 或经端口注入。
SERVICES_EXCEPTIONS = {
    ("crates/context-management-contracts/src/services/effect_ledger.rs", "agent_runtime_contracts"),
    ("crates/context-management-contracts/src/services/effect_ledger.rs", "authorization_and_approval_contracts"),
    ("crates/tool-execution-contracts/src/services/artifact.rs", "agent_runtime_contracts"),
    ("crates/tool-execution-contracts/src/services/artifact.rs", "authorization_and_approval_contracts"),
    ("crates/tool-execution-contracts/src/services/tool_catalog.rs", "agent_runtime_contracts"),
}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path)
    args = parser.parse_args(argv)
    try:
        findings = check()
    except (OSError, ValueError, tomllib.TOMLDecodeError) as error:
        print(f"contracts-boundaries error: {error}", file=sys.stderr)
        return 2
    for finding in findings:
        print(f"[{finding['rule']}] {finding['message']}")
    print(f"Contracts boundaries: {len(findings)} findings")
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps({"findings": findings}, ensure_ascii=False, indent=2) + "\n",
                               encoding="utf-8")
    return int(bool(findings))


if __name__ == "__main__":
    sys.exit(main())
