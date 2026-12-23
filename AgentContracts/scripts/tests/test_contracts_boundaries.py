import importlib.util
from pathlib import Path
import tempfile
import unittest

SCRIPT = Path(__file__).parents[1] / "check_contracts_boundaries.py"
SPEC = importlib.util.spec_from_file_location("contracts_boundaries", SCRIPT)
CB = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CB)


def fixture_repo(directory, crates):
    root = Path(directory) / "AgentContracts"
    (root / "crates").mkdir(parents=True)
    (root / "Cargo.toml").write_text(
        '[workspace]\nmembers = []\n[workspace.dependencies]\n', encoding="utf-8")
    for name, (manifest, sources) in crates.items():
        crate = root / "crates" / name
        (crate / "src").mkdir(parents=True)
        (crate / "Cargo.toml").write_text(manifest, encoding="utf-8")
        for rel, text in sources.items():
            path = crate / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return root


class ContractsBoundaries(unittest.TestCase):
    def run_check(self, root):
        original = CB.ROOT
        CB.ROOT = root
        try:
            return CB.check()
        finally:
            CB.ROOT = original

    def test_business_contract_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "permission-contracts": ('[package]\nname="permission-contracts"\nversion="0.1.0"\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-declarations" for f in findings))

    def test_core_dependency_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "fs-contracts": ('[package]\nname="fs-contracts"\nversion="0.1.0"\n'
                                 '[dependencies]\nx = { git = "ssh://git@gitcode.com/rit-cac/AgentCore.git" }\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-no-core" for f in findings))

    def test_spec_framework_dependency_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "agent-core-spec": ('[package]\nname="agent-core-spec"\nversion="0.1.0"\n'
                                    '[dependencies]\ncordis-rs = "1"\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-leaf" for f in findings))

    def test_services_cross_unit_use_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "fs-contracts": ('[package]\nname="fs-contracts"\nversion="0.1.0"\n', {
                    "src/services/file.rs": "use model_access_contracts::Model;\n",
                }),
                "model-access-contracts": ('[package]\nname="model-access-contracts"\nversion="0.1.0"\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-services" for f in findings))

    def test_services_local_reexport_and_third_party_are_allowed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "fs-contracts": ('[package]\nname="fs-contracts"\nversion="0.1.0"\n', {
                    "src/services/file.rs": (
                        "mod guard;\npub use guard::*;\n"
                        "use core_contracts::SessionId;\nuse serde_json::Value;\nuse url::Url;\n"
                    ),
                }),
            })
            findings = self.run_check(root)
            self.assertFalse(any(f["rule"] == "contracts-services" for f in findings))

    def test_registered_services_gap_passes(self):
        rel, namespace = sorted(CB.SERVICES_EXCEPTIONS)[0]
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                Path(rel).parts[1]: ('[package]\nname="x"\nversion="0.1.0"\n', {
                    "/".join(Path(rel).parts[2:]): f"use {namespace}::Thing;\n",
                }),
            })
            findings = self.run_check(root)
            self.assertFalse(any(f["rule"] == "contracts-services" and namespace in f["message"]
                                 for f in findings))

    def test_inherited_path_to_core_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "task-jobs-contracts": ('[package]\nname="task-jobs-contracts"\nversion="0.1.0"\n'
                                        '[dependencies]\noutside.workspace = true\n', {}),
            })
            ws = root / "Cargo.toml"
            ws.write_text(ws.read_text(encoding="utf-8").replace(
                "[workspace.dependencies]\n",
                '[workspace.dependencies]\noutside = { path = "../AgentCore/crates/common/agent-core-kernel", package = "agent-core-kernel" }\n'),
                encoding="utf-8")
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-no-core" for f in findings))

    def test_spec_banned_alias_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "agent-core-spec": ('[package]\nname="agent-core-spec"\nversion="0.1.0"\n'
                                    '[dependencies]\ndb = { package = "rusqlite", version = "0.32" }\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-leaf" for f in findings))

    def test_unreviewed_unit_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "extension-management-contracts": ('[package]\nname="extension-management-contracts"\nversion="0.1.0"\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-declarations" for f in findings))

    def test_services_single_file_layout_is_scanned(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "task-jobs-contracts": ('[package]\nname="task-jobs-contracts"\nversion="0.1.0"\n', {
                    "src/services.rs": "pub use agent_runtime_contracts::EffectLedger;\n",
                }),
                "agent-runtime-contracts": ('[package]\nname="agent-runtime-contracts"\nversion="0.1.0"\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-services" for f in findings))

    def test_services_type_alias_cross_unit_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "agent-runtime-contracts": ('[package]\nname="agent-runtime-contracts"\nversion="0.1.0"\n', {
                    "src/services/events.rs": "pub type Approval = authorization_and_approval_contracts::Record;\n",
                }),
                "authorization-and-approval-contracts": ('[package]\nname="authorization-and-approval-contracts"\nversion="0.1.0"\n', {}),
            })
            findings = self.run_check(root)
            self.assertTrue(any(f["rule"] == "contracts-services" for f in findings))

    def test_services_declared_third_party_not_flagged(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {
                "task-jobs-contracts": ('[package]\nname="task-jobs-contracts"\nversion="0.1.0"\n'
                                        '[dependencies]\nsemver = "1"\n', {
                    "src/services.rs": "pub use semver::Version;\n",
                }),
            })
            findings = self.run_check(root)
            self.assertFalse(any(f["rule"] == "contracts-services" and "semver" in f["message"] for f in findings))

    def test_stale_services_exception_is_reported(self):
        with tempfile.TemporaryDirectory() as directory:
            root = fixture_repo(directory, {})
            findings = self.run_check(root)
            stale = [f for f in findings if f["rule"] == "stale-exception"]
            self.assertEqual(len(stale), len(CB.SERVICES_EXCEPTIONS))


if __name__ == "__main__":
    unittest.main()
