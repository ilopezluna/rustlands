# Credits

All art in this repository is CC0. Every pack was fetched from the
`bill2432/kenney-2d-mirror` GitHub mirror, whose `manifest.json` pins the
SHA256 of the original kenney.nl zip (both hashes verified before use — see
`scripts/extract-sprites.py` for the exact per-sprite tile coordinates, and
the mirror's manifest for the pack-level hashes).

| Source | License | Used for | Mirror SHA256 (pack) |
| --- | --- | --- | --- |
| [Kenney · Roguelike/RPG pack](https://kenney.nl/assets/roguelike-rpg-pack) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | terrain (grass/dirt), tents and hut fronts (towns), sack/coins/book (supply piles) | `8e7d2378f8f794245645f6d7dc7aeeb246791410a7e512293c594b46a5a9524b` |
| [Kenney · Tiny Town](https://kenney.nl/assets/tiny-town) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | crenellated wall (blocked tiles), building facades (town_hall, capital), archery target | `9768692dccff1d706408a5aedd6ca4f6cd1409506cbc84cb2f862919764be977` |
| [Kenney · Micro Roguelike](https://kenney.nl/assets/micro-roguelike) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | 8px people (raider/rifleman/archer/wolf unit sprites, hero avatar) | `e90f4588718cced640f274e8017370835a2ad59833c8eb5ca5e8c4b7a02d0626` |

No commercial-game assets (including Heroes of Might and Magic III) are used
anywhere in this repository or its history, per the asset policy in
`docs/ASSETS.md`. `cargo fmt`-equivalent: none of these files are modified
beyond nearest-neighbor scaling to 32×32 for the 32px tile board.
