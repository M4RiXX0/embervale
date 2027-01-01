"""Checks that don't need a window or a release build."""

import importlib.util
import io
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch

import dev


class DevTests(unittest.TestCase):
    def test_legacy_generator_only_applies_to_requested_benchmark(self):
        flag = "EMBERVALE_BENCH_HIGHLANDS"
        with patch.dict(os.environ, {flag: "old"}):
            self.assertEqual(dev.benchmark_env(True)[flag], "1")
            self.assertNotIn(flag, dev.benchmark_env(False))
            self.assertEqual(os.environ[flag], "old")

    def test_bench_medians_per_seed(self):
        output = io.StringIO()
        with redirect_stdout(output):
            dev.bench_summary("""test world::compare_sizes ... sample 123 560 6 9 2 5
sample 456 900 18 2 10 5
sample 123 560 8 3 4 5
test world::tests::local_read_benchmark ... local_reads 110 52
local_reads 110 54""")
        self.assertIn("full16=7.0, edit16=3.0", output.getvalue())
        self.assertIn("full16=18, edit16=10", output.getvalue())
        self.assertIn("110 niepustych): 53.0", output.getvalue())
        with self.assertRaises(ValueError):
            dev.bench_summary("running 0 tests")

    def test_play_uses_persistent_test_directory(self):
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(dev, "TARGET", Path(tmp)),
            patch.object(dev, "run") as run,
            patch.dict(os.environ, EMBERVALE_DATA="real-worlds"),
            patch("sys.argv", ["dev.py", "play", "--release"]),
            redirect_stdout(io.StringIO()),
        ):
            dev.main()
            cmd, options = run.call_args
            self.assertEqual(cmd, ("cargo", "run", "--locked", "--release"))
            self.assertEqual(Path(options["env"]["EMBERVALE_DATA"]), Path(tmp) / "dev-data")
            self.assertEqual(os.environ["EMBERVALE_DATA"], "real-worlds")

    @unittest.skipUnless(importlib.util.find_spec("PIL"), "Pillow is optional")
    def test_generators_stage_before_applying(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            shutil.copytree(
                dev.ROOT / "tools", root / "tools", ignore=shutil.ignore_patterns("__pycache__")
            )
            cmd = [sys.executable, root / "tools/generate.py", "all"]
            subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, cwd=root)
            self.assertFalse((root / "assets").exists())
            (stage,) = (root / "target").glob("generated-*")
            pngs = {p.relative_to(stage) for p in stage.rglob("*.png")}
            self.assertIn(Path("textures/blocks/stone.png"), pngs)
            self.assertIn(Path("ui/menu/logo.png"), pngs)
            self.assertIn(Path("textures/blocks/blueberry_bush.png"), pngs)
            self.assertIn(Path("textures/items/raspberry.png"), pngs)
            self.assertIn(Path("ui/hud/lake.png"), pngs)
            self.assertIn(Path("ui/hud/heart.png"), pngs)
            for path in pngs:
                self.assertTrue((dev.ROOT / "assets" / path).is_file(), path)
            subprocess.run([*cmd, "--apply"], check=True, stdout=subprocess.DEVNULL, cwd=root)
            for path in pngs:
                self.assertEqual((stage / path).read_bytes(), (root / "assets" / path).read_bytes())

    def test_smoke_isolates_each_view_and_preserves_settings(self):
        runs = []

        def capture(*cmd, env, log):
            data = Path(env["EMBERVALE_DATA"])
            self.assertEqual(data, log.parent / "data")
            self.assertEqual((data / "graphics.ron").read_bytes(), b"(distance:2)")
            self.assertEqual((data / "language.ron").read_text(), "en")
            self.assertNotIn("BLOCKCRAFT_SCREENSHOT", env)
            runs.append((data, cmd))
            return "Smoke test: zakonczono 180 aktualizacji aplikacji."

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            settings = root / "graphics.ron"
            settings.write_bytes(b"(distance:2)")
            argv = ["dev.py", "smoke", "energy", "stream", "--graphics", str(settings), "--language", "en"]
            with (
                patch.object(dev, "TARGET", root),
                patch.object(dev, "run", capture),
                patch.dict(os.environ, BLOCKCRAFT_SCREENSHOT="old.png"),
                patch("sys.argv", argv),
                redirect_stdout(io.StringIO()),
            ):
                dev.main()
            self.assertNotEqual(runs[0][0], runs[1][0])
            self.assertIn("--fixed-view", runs[0][1])
            self.assertIn("--energy-view", runs[0][1])
            self.assertIn("--stream-view", runs[1][1])
            self.assertNotIn("--fixed-view", runs[1][1])
            self.assertEqual(settings.read_bytes(), b"(distance:2)")

    def test_smoke_rejects_missing_screenshot_and_incomplete_run(self):
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(dev, "TARGET", Path(tmp)),
            patch("sys.argv", ["dev.py", "smoke", "--shot"]),
            redirect_stdout(io.StringIO()),
        ):
            with patch.object(dev, "run", return_value="Smoke test: zakonczono 240"):
                with self.assertRaisesRegex(SystemExit, "Brak zrzutu"):
                    dev.main()
            with patch.object(dev, "run", return_value="Creating new window"):
                with self.assertRaisesRegex(SystemExit, "fixed"):
                    dev.main()


class RepositoryTests(unittest.TestCase):
    def test_smoke_view_names_match_game_flags(self):
        sources = ("src/main.rs", "src/smoke.rs")
        flags = set()
        for source in sources:
            flags.update(re.findall(r'"--([a-z]+)-view"', (dev.ROOT / source).read_text("utf-8")))
        # These are modifiers for another scene, not independent camera presets.
        self.assertEqual(set(dev.VIEWS), flags - {"female", "cooldown"})

    def test_relative_document_links(self):
        for doc in [*dev.ROOT.glob("*.md"), *dev.ROOT.glob("docs/*.md")]:
            for link in re.findall(r'\]\(([^)#\s]+)', doc.read_text("utf-8")):
                if "://" not in link and not link.startswith("mailto:"):
                    self.assertTrue((doc.parent / link).exists(), f"{doc.name}: {link}")

    def test_literal_asset_paths(self):
        # Paths assembled at runtime still need Rust tests or a graphical run.
        literal = re.compile(r'"((?:ui|textures|audio|shaders)/[\w/.-]+\.(?:png|ttf|mp3|wgsl))"')
        for src in (dev.ROOT / "src").rglob("*.rs"):
            for name in literal.findall(src.read_text("utf-8")):
                self.assertTrue((dev.ROOT / "assets" / name).is_file(), f"{src.name}: {name}")


if __name__ == "__main__":
    unittest.main()
