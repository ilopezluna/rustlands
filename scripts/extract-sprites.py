#!/usr/bin/env python3
"""Extracts the game's sprite set from Kenney CC0 packs (issue #40).

Packs (CC0, fetched from the bill2432/kenney-2d-mirror GitHub mirror whose
manifest.json pins the SHA256 of each original kenney.nl zip):
  - Roguelike/RPG pack  (https://kenney.nl/assets/roguelike-rpg-pack)
      sha256 8e7d2378f8f794245645f6d7dc7aeeb246791410a7e512293c594b46a5a9524b
  - Tiny Town pack      (https://kenney.nl/assets/tiny-town)
      sha256 9768692dccff1d706408a5aedd6ca4f6cd1409506cbc84cb2f862919764be977
  - Micro Roguelike     (https://kenney.nl/assets/micro-roguelike)
      sha256 e90f4588718cced640f274e8017370835a2ad59833c8eb5ca5e8c4b7a02d0626

Runs offline once the zips are present; every output sprite is 32x32
(NEAREST-scaled) written to client/public/sprites/.
"""
from pathlib import Path

import os

try:
    from PIL import Image
except ImportError as exc:  # pragma: no cover - dependency guidance
    raise SystemExit(
        "extract-sprites.py needs Pillow: python3 -m pip install pillow"
    ) from exc

# Paths can be overridden (e.g. packs unpacked elsewhere):
#   RUSTLANDS_RPG_SHEET, RUSTLANDS_TINY_TILES, RUSTLANDS_MICRO_TILES
RPG_SHEET = os.environ.get(
    "RUSTLANDS_RPG_SHEET", "/tmp/rpgpack/Spritesheet/roguelikeSheet_transparent.png"
)
TINY_DIR = os.environ.get("RUSTLANDS_TINY_TILES", "/tmp/townt/Tiles")
MICRO_DIR = os.environ.get("RUSTLANDS_MICRO_TILES", "/tmp/micro/Tiles/Colored")
OUT = Path("client/public/sprites")

try:
    from PIL import Image
except ImportError as exc:  # pragma: no cover - dependency guidance
    raise SystemExit(
        "extract-sprites.py needs Pillow: python3 -m pip install pillow"
    ) from exc

# (file, [(key, (col, row) or tile-number, scale)]) — 17px pitch on the RPG sheet.
RPG = [
    ("terrain_clear", (5, 0), 2),
    ("terrain_clear_b", (9, 1), 2),
    ("terrain_rough", (6, 0), 2),
    ("terrain_rough_b", (6, 1), 2),
    ("pile_scrap", (25, 2), 2),
    ("pile_cells", (45, 10), 2),
    ("pile_components", (50, 15), 2),
    # M9-T2 board dressing: standing props (verified tile coords).
    ("prop_tree_green", (19, 9), 2),
    ("prop_tree_orange", (17, 10), 2),
    ("prop_pine", (18, 10), 2),
    ("prop_cactus", (22, 9), 2),
]
# The two tents are 2x2 tiles on the sheet: key → the union's top-left tile.
RPG_2X2 = {"town_barracks": (46, 10), "town_village_hall": (48, 10)}
TINY = {"town_town_hall": 90, "town_capital": 91, "town_archery_range": 95, "terrain_blocked": 97}
MICRO = {"unit_raiders": 9, "unit_riflemen": 10, "unit_archers": 7, "unit_wolves": 21, "hero_avatar": 4, "unit_scavengers": 5, "unit_ghouls": 11}


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    sheet = Image.open(RPG_SHEET).convert("RGBA")
    for key, loc, scale in RPG:
        col, row = loc
        tile = sheet.crop((col * 17, row * 17, col * 17 + 16, row * 17 + 16))
        tile.resize((32, 32), Image.NEAREST).save(OUT / f"{key}.png")
    for key, (col, row) in RPG_2X2.items():
        tile = sheet.crop((col * 17, row * 17, col * 17 + 33, row * 17 + 33))
        tile.resize((32, 32), Image.NEAREST).save(OUT / f"{key}.png")
    for key, num in {**TINY, **MICRO}.items():
        src = f"{TINY_DIR}/tile_{num:04d}.png" if key in TINY else f"{MICRO_DIR}/tile_{num:04d}.png"
        tile = Image.open(src).convert("RGBA")
        tile.resize((32, 32), Image.NEAREST).save(OUT / f"{key}.png")
    print(f"wrote {len(list(OUT.glob('*.png')))} sprites to {OUT}")


if __name__ == "__main__":
    main()
