"""Cada regra precisa reprovar o erro que já aconteceu (ou quase) e aprovar o código correto."""

import tempfile
import unittest
from pathlib import Path

import check_project_rules as rules


def project(files: dict[str, str]) -> Path:
    root = Path(tempfile.mkdtemp())
    for name, content in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
    return root


class ProjectRulesTest(unittest.TestCase):
    def test_web_colors_and_second_renderer_are_rejected(self):
        for feature in ("web-colors", "tiny-skia"):
            root = project({"Cargo.toml": f'iced = {{ features = ["wgpu", "{feature}"] }}\n'})
            self.assertEqual(len(rules.iced_features(root)), 1, feature)
        ok = project({"Cargo.toml": 'iced = { features = ["wgpu"] }\n# sem web-colors\n'})
        self.assertEqual(rules.iced_features(ok), [])

    def test_ci_toolchain_must_match_the_pinned_one(self):
        files = {
            "rust-toolchain.toml": '[toolchain]\nchannel = "1.100.1"\n',
            ".github/workflows/ci.yml": 'toolchain: "1.99.0"\n',
            ".github/workflows/release.yml": 'toolchain: "1.100.1"\n',
        }
        self.assertEqual(len(rules.toolchain(project(files))), 1)
        files[".github/workflows/ci.yml"] = 'toolchain: "1.100.1" # igual\n'
        self.assertEqual(rules.toolchain(project(files)), [])

    def test_text_sizes_must_follow_the_font_scale(self):
        bad = "x.size(FONT_SIZE_SM)\ny.size(13.0)\n    FONT_SIZE_MD,\n"
        good = 'text("").size(1)\nx.size(theme.fs(FONT_SIZE_SM))\n    theme.fs(FONT_SIZE_MD),\n'
        self.assertEqual(len(rules.font_scale(project({"crates/estudy-ui/src/a.rs": bad}))), 3)
        self.assertEqual(rules.font_scale(project({"crates/estudy-ui/src/a.rs": good})), [])

    def test_fixed_colors_only_in_the_theme_or_illustrations(self):
        line = "let c = Color::from_rgba(0.0, 0.0, 0.0, 0.2);\n"
        self.assertEqual(len(rules.fixed_colors(project({"crates/estudy-ui/src/a.rs": line}))), 1)
        allowed = {
            "crates/estudy-ui-kit/src/theme.rs": line,
        }
        self.assertEqual(rules.fixed_colors(project(allowed)), [])

    def test_phone_colors_only_in_the_tokens(self):
        lib = "apps/estudy-phone/lib/src/"
        line = "final a = Color(0xFF000000);\nfinal b = Colors.red;\nfinal c = Colors.transparent;\n"
        self.assertEqual(len(rules.phone_colors(project({lib + "a.dart": line}))), 2)
        self.assertEqual(rules.phone_colors(project({lib + "theme/tokens.dart": line})), [])

    def test_phone_only_asks_for_the_listed_permissions(self):
        name = "apps/estudy-phone/android/app/src/main/AndroidManifest.xml"
        ask = '<uses-permission\n android:name="android.permission.{}"/>'
        asks = project({name: ask.format("INTERNET") + ask.format("READ_CONTACTS")})
        self.assertEqual(len(rules.phone_permissions(asks)), 1)
        self.assertIn("READ_CONTACTS", rules.phone_permissions(asks)[0])
        self.assertEqual(rules.phone_permissions(project({name: "<manifest/>"})), [])

    def test_only_the_bridge_has_its_own_lints(self):
        own = '[package]\nname = "x"\n[lints.rust]\nunsafe_code = "allow"\n'
        self.assertEqual(len(rules.unsafe_code(project({"crates/x/Cargo.toml": own}))), 1)
        self.assertEqual(rules.unsafe_code(project({"crates/estudy-bridge/Cargo.toml": own})), [])

    def test_converted_screens_reject_typed_insets(self):
        screen = "crates/estudy-ui/src/features/home/card.rs"
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            path = root / screen
            path.parent.mkdir(parents=True)
            path.write_text("a.padding([4.0, 8.0]);\nb.padding(INSET_CARD);\n", encoding="utf-8")
            found = rules.text_insets(root)
        self.assertEqual([line.split(": ")[0] for line in found], [f"{screen}:1"])

    def test_ui_cannot_reach_storage(self):
        manifest = '[dependencies]\nestudy-storage = { path = "x" }\n'
        root = project({"crates/estudy-ui/Cargo.toml": manifest})
        self.assertEqual(len(rules.layering(root)), 1)


if __name__ == "__main__":
    unittest.main()
