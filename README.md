# rustlands

Post-apocalyptic, turn-based strategy in the browser, inspired by *Heroes of Might and Magic III*. No campaigns, no single-player story: **multiplayer is the whole game** — humans vs humans, humans vs AI. Open source, small increments, tests first.

**Status:** all six milestone slices **merged** — M0 skeleton, M1 playable slice (map, movement, pickup, async turns with timer), M2 tactical combat (hex board, rounds, retaliation, ranged, quick-resolve, wired over WS with the browser battle screen), M3 army composition + towns & economy (multi-kind armies, towns on the map, garrison, buildings with prerequisites and prices, daily income, recruitment, town panel in the client), M4 AI players (deterministic greedy bot, bot matches over WS with instant turn resolution) and M5 polish (hero progression with XP and level-ups, adventure-map terrain classes with weighted pathing, battle hit-point strips, CC0 Kenney sprite pass with procedural fallback). Two test-hardening rounds back the suites: 61 core + 19 wire cucumber scenarios, informational coverage in CI, sprites credited in [CREDITS.md](CREDITS.md).

## Pillars (the constraints)

1. **Playable in a web browser** — 2D, Heroes-3-style tiles and sprites, modest animations.
2. **Post-apocalyptic setting** — factions, units, buildings and maps themed accordingly.
3. **Multiplayer only** — no campaigns. PvP and humans vs "computers".
4. **Iterative & incremental** — vertical slices; every slice ships something playable.
5. **Open source.**
6. **Rust server** — authoritative and deterministic.
7. **BDD specs with [cucumber-rs](https://github.com/cucumber-rs/cucumber)** for the game rules.
8. **TDD** — red/green/refactor; when a spec is ambiguous, questions are *batched* and asked once instead of blocking.
9. **GitHub Issues** as the only issue tracker.

## Run locally

One command starts the whole stack — builds the server, installs client deps when missing, clears stale ports, opens the browser:

```sh
scripts/dev.sh              # NO_OPEN=1 skips the browser; PORT/VITE_PORT override ports
```

## Architecture

- **Server (Rust)** — authoritative, deterministic simulation. The single source of truth; clients never simulate rules.
- **Client (TypeScript + Phaser)** — a thin viewer: renders state received from the server, sends player intents.
- **Protocol** — versioned WebSocket messages (intents in, events out). Cucumber specs drive the server through *synthetic clients*, not browsers.
- **Turn model** — asynchronous turns with a per-turn timer (think online chess, not lobby-and-wait).
- **Art** — open assets only (OpenGameArt, itch.io…), post-apocalyptic style. See [docs/ASSETS.md](docs/ASSETS.md) for the license policy: **never** assets from commercial games, including the original HoMM3.

## Working conventions

- Branch + PR, **squash merge**; commits in English.
- Milestones = slices; issues = features, with Gherkin acceptance criteria as their definition of done.
- Ambiguities found while writing a spec are collected and asked in one batch.
- `server/core` is a pure, dependency-free crate: game rules only, deterministic, no I/O. All transport and I/O live outside it.

## Roadmap — vertical slices

| Milestone | Slice | Playable outcome |
| --------- | ----- | ---------------- |
| **M0** | Skeleton | Cargo workspace + Phaser app + CI; WebSocket hello between both ends |
| **M1** | MVP slice | Square-tile map, hero movement, resource pickup, simple auto-resolved combat; 2 human players, async turns with timer — **first playable** |
| **M2** | Tactical combat | HoMM-style battle board: stacks, initiative order, melee/ranged |
| **M3** | Towns & economy | Town screen, buildings, resource costs, unit recruitment |
| **M4** | AI players | Rule-based bot for async play, its behavior written as Gherkin specs |
| **M5** | Polish | Hero progression, terrain variety, open-asset art pass, balance, UX |
| **M6** | Adventure map look & feel | Persistent animated map entities, per-kind map art, HoMM-style top bar and toasts, steering path arrow |
| **M7** | Battle screen look & feel | Textured board, persistent unit stacks, strike/move/shoot animations with damage floats, hero panels, round queue strip |
| **M8** | Town screen and sound | In-canvas town screen, CC0 sound effects and ambience |
| **M9** | Toward the HoMM3 look | Lively terrain on both boards, readable tall units, UI chrome and town backdrop |
| **M10** | The army grows | Battle board pitch and unit scale, two new wasteland creatures |
| **M11** | Town screen 2.0 | One construction per day (build queue completed at the day rollover), garrison transfer dialog |
| **M12** | Combat spells | Hero spell points refilled daily, a level-scaling damage spell and a one-round attack buff, cast once per round from the battle bar |
| **M13** | The world grows | A 36x36 adventure map with generated wilds, HoMM3 movement points and terrain costs, server-side three-state fog, an edge-scroll camera and a minimap |
| **M14** | The economy gains tempo | Four hall tiers whose income doubles (a new city hall), one creature ladder with levels, weekly growth and prices that also sells the starting riflemen, and dwelling pools that refill each week instead of an unlimited shop |
| **M15** | Towns change hands | An enemy town is a siege you win and capture (garrison fight, buildings and stock kept), a fort–citadel–castle chain that multiplies growth and stiffens the walls, and a town that hires you a new hero after yours dies |
| **M16** | The third rank | Kennel, wolf den and crypt put the upper half of the creature ladder on sale, a paged recruit panel fits all six kinds in one screen, and the bot takes any town it can beat |
| **M17** | The hero becomes someone | Four primary stats replace the flat level bonus, a level-up offers two options and waits for the pick, and four secondary skills upgrade the map's own levers (logistics, pathfinding, scouting, mysticism) |
| **M18** | The map pays out | Artefacts lie on the map and walk into a six-slot bag, three of them pull the levers a hero already has (a longer day, a stiffer battle side, more spell points), and an inventory row plus map sprites make the loot visible |
| **M19** | The book opens | Sixteen spells pinned in one table across four schools and served to the battle bar, a three-tier mage guild whose level caps what a visiting hero can learn, and two adventure spells (town portal, far sight) cast from a map HUD built off the snapshot |
| **M20** | The map pays out | Mines a hero takes by stepping on them that pay their owner every day, chests that stop the walk and ask scrap-or-experience, and guard posts that wall a pass until an army breaks them |
| **M21** | Content widens | Six upgraded creature kinds bought for a price per creature through a forge the town builds, a menu on the owner's snapshot that the army row and the recruit panel turn into buttons, and a bot that spends what recruiting leaves |
| **M22** | The fight has more voices | Morale and luck rolled from a seed the armies carry (a good stack acts twice, a lucky blow lands hard), a town's walls and towers standing on the battle map, and one ability per upgraded kind |
| **M23** | The AI plays the whole game | The bot climbs the town ladder a rung a turn, recruits the kind its army is thinnest in instead of the cheapest, and walks home when an enemy hero closes on its walls |
| **M24** | The towns are not the same | Two factions with their own creature lines: a Settlers barracks sell riflemen and archers, a Swarm barracks sell raiders and scavengers, neither sells the other's, and each seat opens with its own ranks |
| **M31** | The look | A painted 2:1 isometric map with the settlement and its trees standing on their own tiles, a battle board of honeycomb hexes with creatures twice the hex on stand shadows, and a hero window with portrait, level and experience, the four stats, seven army slots and what he carries |
| **M30** | The machines of war | A carried ballista that shoots every round and a catapult that answers a wall, bought at a blacksmith and carried into the fight |
| **M29** | The ladder goes deeper | Five rungs per faction — sentinels and wardens for the Settlers, brutes and hive lords for the Swarm — with their own dwellings and forge halves (steadfast, aegis, frenzy, spawn) |
| **M28** | The scenario has a goal | An objective and a month's clock per match, a score when time runs out (`towns × 1000 + creatures + stock / 10`), and a HUD that names the goal and the screen that says why it ended |
| **M27** | The hero is a roster | Up to three heroes per seat, each moving on its own, handing stacks to each other on one tile, and a strip that says which one the map will move |
| **M26** | The market converts | A marketplace that trades two of anything for one of what you need, a town panel with the six pairs, and a bot that stops hoarding what it cannot spend |
| **M25** | The map has more to give | Learning stones that pay a thousand points once per seat, arenas that ask which stat to sharpen, and neutral dwellings you take by force and then buy from a week at a time |

## Why not build on an existing HoMM engine?

VCMI and fheroes2 are great engines but legally require the original game's assets and are written in C++; they can't host an original post-apocalyptic IP in an open-source repo. `rustlands` is written from scratch.
