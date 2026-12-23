"""Keep the published API reference complete, linked, and tied to reviewed code."""
from copy import deepcopy
import hashlib
from html.parser import HTMLParser
import json
import subprocess
from pathlib import Path
import sys
import tempfile
import unittest
from urllib.parse import unquote, urljoin, urlsplit
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "cordis_api_audit"))
import build_api_reference as reference
import tutorial_reference as tutorial
import build_native_review as review


class Elements(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = []
        self.apis = []
        self.links = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            self.ids.append(attrs["id"])
        if "data-api" in attrs:
            self.apis.append(attrs["data-api"])
        if tag == "a" and "href" in attrs:
            self.links.append(attrs["href"])


class ApiReferenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        temporary_root = reference.ROOT / 'tmp'
        temporary_root.mkdir(parents=True, exist_ok=True)
        temporary = tempfile.TemporaryDirectory(prefix='cordis-api-test-', dir=temporary_root)
        cls.addClassCleanup(temporary.cleanup)
        cls.reference_inventory = reference.generate_inventory(reference.ROOT, Path(temporary.name))

    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.source = self.root / "sample.rs"
        self.source.write_text("pub struct Sample;\n", encoding="utf-8")
        self.row = dict(id="Sample", kind="struct", signature="Sample", file="sample.rs", line=1,
                        source_sha256=hashlib.sha256(self.source.read_bytes()).hexdigest())
        self.inventory = dict(count=1, apis=[self.row])
        self.modules = [dict(id="sample", owners=["Sample"])]

    def validate(self, **changes):
        args = dict(root=self.root, inventory=self.inventory,
                    modules=self.modules, overrides={}, ts_links=[])
        args.update(changes)
        return reference.validate_inventory(**args)

    def test_tutorial_code_fences_are_literal_and_escaped(self):
        rendered, _ = tutorial.markdown('# Guide\n\n```rust\n"[x](missing.rs) <script>"\n```')
        self.assertIn('[x](missing.rs)', rendered)
        self.assertIn('&lt;script&gt;', rendered)
        self.assertNotIn('<a ', rendered)

    def test_tutorial_table_preserves_pipes_in_inline_code(self):
        rendered, _ = tutorial.markdown('| Key | Value |\n|---|---|\n| Command | `a | b` |')
        self.assertIn('<td><code>a | b</code></td>', rendered)
        self.assertEqual(rendered.count('<td>'), 2)

    def test_duplicate_tutorial_sections_are_rejected(self):
        with self.assertRaisesRegex(ValueError, 'Duplicate tutorial heading'):
            tutorial.markdown('# Guide\n\n## Setup\n\n## Setup')

    def test_tutorial_snippets_are_read_from_compiled_source(self):
        example = self.root / tutorial.EXAMPLES['core']
        example.parent.mkdir(parents=True)
        example.write_text('// tutorial:start demo\n    let count = 2;\n// tutorial:end demo\n', encoding='utf-8')
        directive = '<!-- tutorial:snippet core:demo -->'
        rendered = tutorial.expand_examples(directive, self.root)
        self.assertIn('```rust\nlet count = 2;\n```', rendered)
        example.write_text(example.read_text(encoding='utf-8').replace('= 2', '= 3'), encoding='utf-8')
        self.assertIn('let count = 3;', tutorial.expand_examples(directive, self.root))

    def test_missing_duplicate_or_reversed_tutorial_regions_are_rejected(self):
        for source in [
            '// tutorial:start demo\nlet a = 1;\n',
            '// tutorial:start demo\n// tutorial:start demo\nlet a = 1;\n// tutorial:end demo\n',
            '// tutorial:end demo\nlet a = 1;\n// tutorial:start demo\n',
        ]:
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, 'tutorial example'):
                tutorial.example_region(source, 'demo')

    def test_malformed_or_unknown_tutorial_source_is_rejected(self):
        for directive in ['<!-- tutorial:snippet core: -->', '<!-- tutorial:snippet missing:demo -->']:
            with self.subTest(directive=directive), self.assertRaisesRegex(ValueError, 'tutorial example'):
                tutorial.expand_examples(directive, self.root)

    def test_tutorial_links_resolve_relative_to_markdown_not_generated_html(self):
        source = self.root / tutorial.SOURCE
        output = self.root / tutorial.OUTPUT
        source.parent.mkdir(parents=True, exist_ok=True)
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text('', encoding='utf-8')
        sample = self.root / 'examples/tool.rs'
        sample.parent.mkdir(parents=True)
        sample.write_text('// tool', encoding='utf-8')
        source.write_text('# Guide\n\n## Setup\n\n[tool](../examples/tool.rs) [self](#setup) [API](rust-cordis-api/index.html)', encoding='utf-8')
        rendered, navigation = tutorial.render_tutorial(self.root)
        self.assertIn('href="../../examples/tool.rs"', rendered)
        self.assertIn('href="#tutorial-setup"', rendered)
        self.assertIn('href="#overview"', rendered)
        self.assertIn('href="#tutorial-setup"', navigation)
        self.assertIn('href="../rust-cordis-tutorial.md"', rendered)

    def test_changed_body_cannot_use_an_old_review_even_with_the_same_api_name(self):
        self.validate()
        self.source.write_text("pub struct Sample; // implementation changed\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "inventory is stale"):
            self.validate()

    def test_review_join_rejects_an_old_ast_even_if_the_manual_tree_digest_is_current(self):
        old = {"id": "Sample", "kind": "struct", "file": str(self.source.relative_to(self.root)), "source_sha256": self.row["source_sha256"]}
        self.source.write_text("pub struct Sample { pub changed: bool }\n", encoding="utf8")
        with patch.object(review, 'check_reviewed_sources'), patch.object(review, 'rules', {}):
            with self.assertRaisesRegex(ValueError, "AST source changed"):
                review.review_inventory(self.root, {"count": 1, "apis": [old]})

    def test_new_public_primitive_requires_an_explicit_module(self):
        row = {**self.row, "id": "AnotherPrimitive"}
        with self.assertRaisesRegex(ValueError, "no primitive module"):
            self.validate(inventory=dict(count=2, apis=[self.row, row]))

    def test_removed_api_cannot_leave_a_module_override_or_ts_badge(self):
        with self.assertRaisesRegex(ValueError, "module override"):
            self.validate(overrides={"Removed::method": "sample"})
        with self.assertRaisesRegex(ValueError, "TS correspondence"):
            self.validate(ts_links=[dict(rust=["Removed::method"], ts=[])])

    def test_ts_badge_must_use_a_confirmed_fixed_release_source(self):
        with self.assertRaisesRegex(ValueError, "Unknown pinned TS API"):
            self.validate(ts_links=[dict(rust=["Sample"], ts=[("ctx.on()", "https://unpkg.com/@deepseek-ai/cordis@latest/src/events.ts")])])
        _, links = self.validate(ts_links=[dict(rust=["Sample"], ts=[("ctx.on()", "https://unpkg.com/@deepseek-ai/cordis@4.0.5/src/events.ts")])])
        self.assertEqual(len(links['Sample']), 1)

    def test_signature_and_description_changes_invalidate_the_generated_html(self):
        output = self.root / "index.html"
        reference.write_or_check(output, "signature and reviewed description", False)
        reference.write_or_check(output, "signature and reviewed description", True)
        with self.assertRaisesRegex(ValueError, "reference is stale"):
            reference.write_or_check(output, "changed signature or reviewed description", True)

    def test_missing_complete_example_guide_blocks_generation_and_check(self):
        manifest = self.root / "crates/cordis-rs/Cargo.toml"
        manifest.parent.mkdir(parents=True)
        manifest.write_text('[package]\nversion="0.0.0"\n', encoding="utf-8")
        for path in ["missing-guide.md", "", None, str(self.source.resolve()),
                     "/sample.rs", "C:/sample.rs", "../sample.rs", "sample.rs#missing", "sample.rs?query", "a\\sample.rs"]:
            modules = [dict(examples=[], sections=[dict(example_guide=path)])]
            for check in [False, True]:
                with self.subTest(check=check, path=path), patch.object(reference, "MODULES", modules), \
                        patch.object(reference, "validate_inventory", return_value=({}, {})):
                    with self.assertRaisesRegex(ValueError, "Missing reference example guide"):
                        reference.build_from_inventory(self.root, dict(native_version="0.0.0"), check)

    def test_complete_example_link_resolves_to_the_validated_file(self):
        path = "guide 空格%name.md"
        target = self.root / path
        target.touch()
        modules = [dict(sections=[dict(example_guide=path)])]
        with patch.object(reference, "MODULES", modules):
            href = reference.resolve_example_guides(self.root)[path]
        browser_url = urljoin((self.root / "docs/rust-cordis-api/index.html").as_uri(), href)
        self.assertEqual(browser_url, target.as_uri())
        self.assertEqual(unquote(urlsplit(browser_url).path), unquote(urlsplit(target.as_uri()).path))

    def test_html_contains_every_author_record_once_and_every_internal_link_resolves(self):
        root = reference.ROOT
        inventory = self.reference_inventory
        _, counterparts = reference.validate_inventory(root, inventory)
        rendered = reference.render(inventory, counterparts)
        for region, source in [("static-plan", "examples/plugins/cordis-static-plan/build.rs"),
                               ("emit-now", "crates/cordis-rs/examples/plugin_author.rs")]:
            expected = (f'<pre class="example-code"><code>{reference.escape(reference.example_region(region))}</code></pre>\n'
                        f'<p class="examples"><a href="../../{source}">')
            self.assertTrue(expected in rendered, f"{region} must link to {source}")
        self.assertIn('<a href="../../docs/cordis-static-dependencies.md">完整可运行示例', rendered)
        elements = Elements()
        elements.feed(rendered)
        self.assertEqual(len(elements.ids), len(set(elements.ids)))
        expected = {row["id"] for row in inventory["apis"] if reference.is_author_api(row["id"])}
        self.assertEqual(set(elements.apis), expected)
        self.assertEqual(len(elements.apis), len(expected))
        for link in elements.links:
            if link.startswith("#"):
                self.assertIn(link[1:], elements.ids)
            elif ":" not in link:
                self.assertTrue((root / "docs/rust-cordis-api" / link.split("#")[0]).resolve().is_file(), link)

    def test_existing_event_bookmarks_keep_their_original_lessons(self):
        _, counterparts = reference.validate_inventory(reference.ROOT, self.reference_inventory)
        rendered = reference.render(self.reference_inventory, counterparts)
        expected = {
            "guide-events-17": "提交前捕获通知",
            "guide-events-18": "Registration & Dispatch Checks",
            "guide-events-19": "await 与时序",
            "guide-events-20": "收集每个监听的返回值",
        }
        for target, title in expected.items():
            section = rendered.split(f'<section class="lesson" id="{target}"', 1)[1].split('</section>', 1)[0]
            self.assertIn(f'<h2>{reference.escape(title)}</h2>', section)
            self.assertIn(f'href="#{target}"', rendered)

    def test_author_view_keeps_managed_calls_and_omits_host_directory_access(self):
        for identity in ["Plugin::apply", "PluginRunContext::get", "PluginRunContext::on", "PluginRunContext::once", "PluginRunContext::plugin", "PluginRunContext::effect", "PluginRunContext::effect_named", "Listener::options", "Context::with_event_routing", "Context::serial", "Context::dispatch", "Context::events", "EventsService::dispatch", "DispatchCallback::call", "Dispatch::collect", "Context::emit", "Context::waterfall"]:
            self.assertTrue(reference.is_author_api(identity), identity)
        for identity in ["Runtime::new", "sdk::ReflectView::get", "Context::spawn", "loader::__runtime_identity", "PluginRunContext::service_snapshot", "PluginRunContext::mount"]:
            self.assertFalse(reference.is_author_api(identity), identity)

    def test_service_directory_helpers_are_not_public_api_records(self):
        identities = {row["id"] for row in self.reference_inventory["apis"]}
        self.assertNotIn("Context::lookup_service", identities)
        self.assertNotIn("Context::peek_service", identities)
        self.assertIn("Context::get", identities)
        self.assertIn("sdk::ReflectView::get", identities)

    def test_event_selection_engine_is_private_and_bound_callbacks_are_public(self):
        identities = {row["id"] for row in self.reference_inventory["apis"]}
        self.assertNotIn("Context::select", identities)
        self.assertNotIn("Context::prepare_dispatch", identities)
        self.assertFalse(any(identity.startswith("EventDispatch") for identity in identities))
        for identity in ["Context::events", "EventsService::dispatch", "DispatchCallback::call", "Dispatch::collect"]:
            self.assertIn(identity, identities)

    def test_review_cli_includes_new_dispatch_rules(self):
        root = reference.ROOT
        with tempfile.TemporaryDirectory(prefix="cordis-review-cli-", dir=root / "tmp") as temporary:
            source = Path(temporary) / "ast.json"
            output = Path(temporary) / "reviewed.json"
            source.write_text(json.dumps(self.reference_inventory), encoding="utf-8")
            subprocess.run([
                sys.executable, "-B", str(root / "scripts/cordis_api_audit/build_native_review.py"),
                "--root", str(root), "--input", str(source), "--output", str(output),
            ], check=True, capture_output=True, text=True)
            rows = {row["id"]: row for row in json.loads(output.read_text(encoding="utf-8"))["apis"]}
            for identity in ["Context::events", "DispatchCallback::call", "Dispatch::collect"]:
                self.assertIn("crates/cordis-rs/tests/events_dispatch.rs", rows[identity]["verification"])

    def test_example_regions_distinguish_immediate_emit_and_awaited_parallel(self):
        self.assertIn("ctx.parallel::<ToolFinished>", reference.example_region("emit"))
        self.assertIn(".await?", reference.example_region("emit"))
        self.assertIn("ctx.emit::<ToolFinished>", reference.example_region("emit-now"))
        self.assertNotIn(".await", reference.example_region("emit-now"))
        with self.assertRaisesRegex(ValueError, "compiled example"):
            reference.example_region("unknown-region")

    def test_api_text_is_escaped_in_markup_and_search_payload(self):
        root = reference.ROOT
        inventory = deepcopy(self.reference_inventory)
        row = next(row for row in inventory["apis"] if row["id"] == "Context::emit")
        row["notes"] = '</script><script>alert("escaped")</script>'
        rendered = reference.render(inventory, {})
        self.assertNotIn(row["notes"], rendered)
        self.assertIn("&lt;/script&gt;", rendered)
        self.assertIn("\\u003c/script>", rendered)

    def test_type_signatures_preserve_generics_and_required_trait_bounds(self):
        inventory = self.reference_inventory
        rows = {row["id"]: row for row in inventory["apis"]}
        self.assertIn("<", rows["ServiceRef"]["signature"])
        self.assertIn("Service", rows["ServiceRef"]["signature"])
        self.assertIn("Send", rows["Event"]["signature"])
        self.assertIn("Sync", rows["Event"]["signature"])

    def test_intermediate_api_data_cannot_be_written_to_documentation(self):
        with self.assertRaisesRegex(ValueError, 'ignored tmp/target'):
            reference.intermediate_directory(self.root, self.root / 'docs/generated')
        expected = (self.root / 'tmp/generated').resolve()
        self.assertEqual(reference.intermediate_directory(self.root.resolve(), expected), expected)

    def test_body_changes_and_new_native_files_require_an_explicit_review(self):
        for crate in ('cordis-rs', 'cordis-build'):
            with self.subTest(crate=crate):
                native = self.root / 'crates' / crate / 'src'
                native.mkdir(parents=True)
                source = native / 'lib.rs'
                source.write_bytes(b'pub struct Original;\n')
                expected = review.native_source_tree(self.root)
                with patch.object(review, 'REVIEWED_NATIVE_SOURCE_TREE', expected):
                    source.write_bytes(b'pub struct Original;\r\n')
                    review.check_reviewed_sources(self.root)
                    source.write_bytes(b'pub struct Changed;\n')
                    with self.assertRaisesRegex(ValueError, 'Native source changed'):
                        review.check_reviewed_sources(self.root)
                    source.write_bytes(b'pub struct Original;\n')
                    (native / 'new.rs').write_bytes(b'pub struct Added;\n')
                    with self.assertRaisesRegex(ValueError, 'Native source changed'):
                        review.check_reviewed_sources(self.root)

    def test_author_guide_uses_optional_defaults_without_retired_aliases(self):
        sections = [section for module in reference.MODULES for section in module["sections"]]
        operations = [code for section in sections for _, code, _ in section.get("operations", [])]
        self.assertIn("ctx.on::<E>(Listener::sync(callback))", operations)
        self.assertIn("ctx.effect(|ctx| Ok(disposer))", operations)
        self.assertIn("ctx.with_event_routing(routing).parallel::<E>(args).await", operations)
        for retired in ["ctx.listen", "ctx.publish", "ctx.service_ref", "ctx.with_extension"]:
            self.assertFalse(any(retired in code for code in operations), retired)
        self.assertNotIn("compat", {module["id"] for module in reference.MODULES})

    def test_language_adapters_only_link_confirmed_ts_purposes(self):
        links = {identity: entry["ts"] for entry in reference.TS_LINKS for identity in entry["rust"]}
        self.assertEqual(links["Listener::options"][0][0], "ctx.on 的 options")
        self.assertEqual(links["PluginRunContext::effect_named"][0][0], "ctx.effect 的可选 label")
        self.assertNotIn("Context::with_event_routing", links)

    def test_ts_badge_must_name_a_real_fixed_release_api(self):
            with self.assertRaisesRegex(ValueError, "Unknown pinned TS API"):
                self.validate(ts_links=[dict(rust=["Sample"], ts=[("Context.imaginary", "ctx.imaginary()")])])


if __name__ == "__main__":
    unittest.main()
