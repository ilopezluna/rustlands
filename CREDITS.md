# Credits

All art in this repository is CC0. Every pack was fetched from the
`bill2432/kenney-2d-mirror` GitHub mirror, whose `manifest.json` pins the
SHA256 of the original kenney.nl zip (both hashes verified before use — see
`scripts/extract-sprites.py` for the exact per-sprite tile coordinates, and
the mirror's manifest for the pack-level hashes).

| Source | License | Used for | Mirror SHA256 (pack) |
| --- | --- | --- | --- |
| [Kenney · Roguelike/RPG pack](https://kenney.nl/assets/roguelike-rpg-pack) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | terrain (grass/dirt), tents and hut fronts (towns), sack/coins/book (supply piles), board props (trees, pine, cactus) | `8e7d2378f8f794245645f6d7dc7aeeb246791410a7e512293c594b46a5a9524b` |
| [Kenney · Tiny Town](https://kenney.nl/assets/tiny-town) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | crenellated wall (blocked tiles), building facades (town_hall, capital), archery target | `9768692dccff1d706408a5aedd6ca4f6cd1409506cbc84cb2f862919764be977` |
| [Kenney · Micro Roguelike](https://kenney.nl/assets/micro-roguelike) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | 8px people (raider/rifleman/archer/wolf/scavenger/ghoul unit sprites, hero avatar) | `e90f4588718cced640f274e8017370835a2ad59833c8eb5ca5e8c4b7a02d0626` |

## Audio (M8-T2)

All sound is CC0 except the ambience loop (CC BY 3.0, attribution below).
Audio packs were fetched directly from kenney.nl; the per-file SHA256 of
every shipped file (unmodified ogg copies in `client/public/audio/`) is
recorded below and was verified at fetch time.

| Source | License | Shipped as | SHA256 (file) |
| --- | --- | --- | --- |
| [Kenney · Impact Sounds](https://kenney.nl/assets/impact-sounds) `impactMetal_medium_000.ogg` | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `audio/hit.ogg` | `a96f879fec0864a8938e0c745b6996a6c5679c16a234ce31a01cc995e8401003` |
| [Kenney · Impact Sounds](https://kenney.nl/assets/impact-sounds) `impactBell_heavy_000.ogg` | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `audio/bell.ogg` | `94b8bb5f2d43ab65e4bcc32b28562416e9bc2c51d9fd4be1e333660ee52f977f` |
| [Kenney · Interface Sounds](https://kenney.nl/assets/interface-sounds) `click_001.ogg` | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `audio/blip.ogg` | `ccfb7fa0cccdd9faec0eb16033c732b1e308d139d80f799161495d58f7adcdb9` |
| [Kenney · RPG Audio](https://kenney.nl/assets/rpg-audio) `handleCoins.ogg` | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `audio/coin.ogg` | `8a91f969e932df709df80ee124d86a51389eed9b67f22e5e716bc2bbf60d8dab` |
| [Kenney · Music Jingles](https://kenney.nl/assets/music-jingles) `jingles_STEEL00.ogg` | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `audio/win.ogg` | `8799eb726d784ae0aa1a9df80648a873ac60015bc00aea12c8e2dd1431a2bd7d` |
| [Kenney · Music Jingles](https://kenney.nl/assets/music-jingles) `jingles_HIT01.ogg` | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `audio/lose.ogg` | `ddca9df332d7cdab525bbbe62ca26e9d61aa64bfa626d9516d5c53eb91c45322` |
| OpenGameArt · [Wind Loop](https://opengameart.org/content/wind-loop) by AntumDeluge, derived from wind audio by InspectorJ ([www.jshaw.co.uk](http://www.jshaw.co.uk)) — the attribution this license requires | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) | `audio/ambience.ogg` (unmodified loop) | `46fb46bd4b4a89ae523a2f4de781e9a1552fc8febaa2b2b6f039990648240121` |

Audio pack zip SHA256s at fetch time: impact-sounds
`029d734af1582474edf3a694d1b0cebc97c1c152f2f39fa34d4c2bafc5de77f8`,
interface-sounds
`f2193d072726d6758a5f7871b2dcc54dcce0d5c35c6f0a62f92549b327c81232`,
rpg-audio
`6dbeaf8544da958d8f2adcb4a4a4b76c1ade34a05f8ab9edccd327da7375f38b`,
music-jingles
`b729ba57959bd58793d2c5cafa348aaf2655d354f3da35ec4729e03ec77197b8`.

## UI chrome (M9-T3)

| Source | License | Shipped as | SHA256 (file) |
| --- | --- | --- | --- |
| [Kenney · UI Pack: RPG Expansion](https://kenney.nl/assets/ui-pack-rpg-expansion) `panel_brown.png` (unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `ui/panel_brown.png` | `cee150c027a65cd2933d18c7d86083bd7713d7f792037299a9c6561811c9fba7` |
| 〃 `panelInset_brown.png` (unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `ui/panelIn_brown.png` | `80eac03d26866a23fff8783127f90dc8673ee61591a069a4f6b24b3a2ded1101` |
| OpenGameArt · [Ruined City Background](https://opengameart.org/content/ruined-city-background) by TokyoGeisha (`City Background.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) ("No credit necessary") | `screens/town-bg.png` | `4651c5e49797d62f2951839fb0c00cc5d14a75a9509bd482f149dc5c00296ee5` |

Screen-art pack zip SHA256s at fetch time: ui-pack-rpg-expansion
`c69c30c09d74df542842e4ec811735b6d260cd6c9e2ee261d7b894d259a6adb4`,
ruined-city (`City Background.zip`)
`36f2b64f636baf963909122d03cbe12d9013c09b1d5b8e35719295b1265a809e`.

### M31-T1: painted isometric art (CC0)

| Asset | License | Path in repo | SHA256 |
|---|---|---|---|
| OpenGameArt · Isometric Medieval Building Pack 03 (building_1, 128x64 shaded sheet) — CC0 mirror zuujis-cc0/opengameart-2d-art-20 (`buildings_1.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `buildings_1.png` | `85905b810af6601f2513567f51407c6022ecfd90eda7eec5b68d23d50b4b719d` |
| OpenGameArt · Isometric Medieval Building Pack 03 (building_3 sheet) (`buildings_3.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `buildings_3.png` | `b46399a284c5920947c3db4f8347ae9adbeaefff3d939ebc1a95774e7cfba4f2` |
| OpenGameArt · Medieval Props 128x64 shaded sheet (`props.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `props.png` | `57d236a3301d4819d932f2897adc6b6ace4125ae870f0a75dcbc37189956b4da` |
| OpenGameArt · [Crooked Trees](https://opengameart.org/content/crooked-trees) (`tree_1.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `tree_1.png` | `00b60b7a025931b3c023819149756895ec87314f87778b7e2ef69f908d4684f2` |
| OpenGameArt · [Crooked Trees](https://opengameart.org/content/crooked-trees) (`tree_2.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `tree_2.png` | `56dde242a4b71d70a78df3b2141fd78ab20746bf5fd035e2b747ab7e1ffc70d7` |
| OpenGameArt · [Crooked Trees](https://opengameart.org/content/crooked-trees) (`tree_3.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `tree_3.png` | `9478f3d1d24ebd550429cd78469a907f4c390992870bd22bb690c3993333667b` |
| OpenGameArt · [Crooked Trees](https://opengameart.org/content/crooked-trees) (`tree_4.png`, unmodified) | [CC0](https://creativecommons.org/publicdomain/zero/1.0/) | `tree_4.png` | `ad1d0f6881e9b4a9e5e6528096c214ff11708dcbcbb638dbc595f1a36d6e43b9` |

Fetched from the `zuujis-cc0/opengameart-2d-art-20` CC0 mirror of
OpenGameArt (its `LICENSE` file is CC0 1.0). Unmodified: the sheets are sliced
at load time by Phaser (`addSpriteSheet`), never re-encoded.

No commercial-game assets (including Heroes of Might and Magic III) are used
anywhere in this repository or its history, per the asset policy in
`docs/ASSETS.md`. `cargo fmt`-equivalent: none of these files are modified
beyond nearest-neighbor scaling to 32×32 for the 32px tile board.
