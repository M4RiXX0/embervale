"""Odtwórz zestaw PNG w target/ i porównaj go z assets/."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
# Later passes replace the base palette, tool sprites and gathering items.
GROUPS = {
    "textures": ("art", "woodland", "items", "field_items", "grass", "camp", "stations", "characters", "features"),
    "biomes": ("biomes", "coats"),
    "ui": ("ui_icons", "ui_skin", "hud_icons"),
    "logo": ("logo",),
}


def output_dir(folder):
    """Standalone generators write to assets, batch runs use a fresh staging area."""
    path = Path(os.environ.get("EMBERVALE_ART_OUT", ROOT / "assets")) / folder
    path.mkdir(parents=True, exist_ok=True)
    return path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("group", choices=[*GROUPS, "all"])
    parser.add_argument("--apply", action="store_true", help="nadpisz zmienione PNG w assets/")
    args = parser.parse_args()
    try:
        from PIL import Image
    except ImportError:
        sys.exit("Generowanie wymaga Pillow. Zobacz CONTRIBUTING.md.")

    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    output = Path(tempfile.mkdtemp(dir=target, prefix="generated-"))
    print(f"Podgląd: {output}", flush=True)
    for group, scripts in GROUPS.items():
        if args.group in (group, "all"):
            for name in scripts:
                subprocess.run([sys.executable, ROOT / "tools" / f"{name}.py"], check=True,
                               env=dict(os.environ, EMBERVALE_ART_OUT=str(output)))

    files = sorted(output.rglob("*.png"))
    changes = []
    for path in files:
        dest = ROOT / "assets" / path.relative_to(output)
        if dest.exists():
            with Image.open(path) as new, Image.open(dest) as old:
                if new.convert("RGBA") == old.convert("RGBA"):
                    continue
        print(dest.relative_to(ROOT))
        changes.append((path, dest))
    print(f"Wygenerowano {len(files)} PNG. Różnice: {len(changes)}.")
    if args.apply:
        for path, dest in changes:
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dest)
    elif changes:
        print("Zachowano oryginały. Użyj --apply, aby zapisać zmiany.")


if __name__ == "__main__":
    main()
