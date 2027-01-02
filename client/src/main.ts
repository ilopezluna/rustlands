import Phaser from "phaser";

// Server URL overridable via VITE_WS_URL for local runs on busy machines; default is the standard port
const WS_URL = (import.meta.env.VITE_WS_URL as string | undefined) ?? "ws://localhost:3000/ws";

const TILE = 36;

// ---- M31-T1: the adventure map is 2:1 isometric ----
// A map tile is a 96×48 diamond. The logical grid, the wire and the fog bitmap
// are untouched: only the projection changes, through these four helpers.
const ISO_W = 96;
const ISO_H = 48;
// `MAP`/`MAPH` are declared further down, so the world size is a function.
const worldW = (): number => (MAP + MAPH) * (ISO_W / 2);
const worldH = (): number => (MAP + MAPH) * (ISO_H / 2) + ISO_H * 2;

/// The centre of a tile on screen.
function tileCentre(x: number, y: number): { x: number; y: number } {
  return {
    x: (x - y + MAPH) * (ISO_W / 2),
    y: (x + y) * (ISO_H / 2) + ISO_H,
  };
}

/// Screen back to the grid: the inverse of `tileCentre`.
function tileAt(wx: number, wy: number): { x: number; y: number } {
  const a = wx / (ISO_W / 2) - MAPH; // x − y
  const b = (wy - ISO_H) / (ISO_H / 2); // x + y
  return { x: Math.round((a + b) / 2), y: Math.round((b - a) / 2) };
}

/// The four corners of a tile's diamond, clockwise from the top.
function tileDiamond(cx: number, cy: number, grow = 0): { x: number; y: number }[] {
  return [
    { x: cx, y: cy - ISO_H / 2 - grow },
    { x: cx + ISO_W / 2 + grow * 2, y: cy },
    { x: cx, y: cy + ISO_H / 2 + grow },
    { x: cx - ISO_W / 2 - grow * 2, y: cy },
  ];
}
// The adventure grid ships its own dims with every snapshot (M13-T1): 36x36 now,
// and these track it. The camera (M13-T3) shows a 16-tile window of that world.
const HOME_VIEW = 16;
let MAP = HOME_VIEW;
let MAPH = HOME_VIEW;
const ROWH = 28;
const B_COLS = 15;
const B_ROWS = 11;
// M31-T3: the battle field keeps its own hex size — narrower than the map tile
// so a two-hex-wide creature (64 px) still fits inside the 576 px board, and
// centred so the edge columns' sprites are not clipped by the canvas.
const HEXW = 32;
const HEX_X0 = (B_COLS * TILE + TILE - (B_COLS * HEXW + HEXW)) / 2;
const BATTLE_TOP = 96;
// M13-T3: the core's HERO_SIGHT, mirrored so the client can tell the three fog
// states apart (seen-but-out-of-sight vs visible right now).
const HERO_SIGHT = 5;
// Edge scrolling: how close to the frame's edge starts it, and how fast.
const EDGE_PX = 28;
const EDGE_SPEED = 7;
const COL = { grid: 0x232323, p1: 0xf5b942, p2: 0x6ec7f5, pile: 0x6ee7a8, stack: 0xf87171 };

type Pos = { x: number; y: number };
type Hex = { col: number; row: number };

// M17-T2/T3: one level-up option — a primary stat or a skill rank, tagged the
// way the core's `Offer` serializes.
type Offer = { kind: "stat"; stat: string } | { kind: "skill"; skill: string; rank: number };

// M31-T4: one hero as the wire ships it. The same full shape rides the seat's
// `hero` (the first) and EVERY entry of `heroes` (M27-T1), so the hero window
// can show any member of the roster without a second payload.
type Hero = {
  name: string;
  pos: Pos;
  movement_points: number;
  level?: number;
  xp?: number;
  attack?: number;
  defense?: number;
  power?: number;
  knowledge?: number;
  mana?: number;
  mana_max?: number;
  // M17-T2: levels waiting for this seat's pick (owner-only on the wire).
  pending?: { level: number; options: Offer[] }[];
  // M17-T3: learned secondary skills (owner-only, like the offer).
  skills?: { kind: string; rank: number }[];
  // M18-T1: what the hero carries (owner-only on the wire).
  artifacts?: string[];
  // M19-T3: the book the hero's mage guild taught (owner-only, like skills).
  spells?: string[];
  army: { kind: string; count: number }[];
  machines?: string[];
};

type View = {
  match_id: string;
  you: number;
  day: number;
  current_player: number;
  turn_seconds: number;
  // M28-T1: the scenario's goal, its countdown, and why the match ended.
  objective?: string | null;
  days_left?: number | null;
  win_reason?: string | null;
  winner: number | null;
  map_w?: number;
  map_h?: number;
  terrain?: string;
  // M13-T3: what this seat has ever seen, one '0'/'1' mark per tile (x-major).
  seen?: string;
  players: {
    id: number;
    alive: boolean;
    scrap: number;
    cells: number;
    components: number;
    hero: Hero | null;
    // M27-T3: the whole roster; `hero` above is the first of them.
    heroes?: Hero[];
  }[];
  piles: { pos: Pos; resource: string; amount: number }[];
  // M18-T1: artefacts this seat has seen. They are not obstacles: the advisory
  // router walks over them, so `occupied()` must never learn this list.
  artifacts: { pos: Pos; kind: string }[];
  neutrals: { pos: Pos; count: number; kind: string }[];
  towns: {
    owner: number;
    pos: Pos;
    // M24-T1: the town's line, and the kinds it can sell right now.
    faction?: string;
    recruitable?: string[];
    buildings: string[];
    garrison: { kind: string; count: number }[];
    queued?: string | null;
    available?: { kind: string; count: number }[];
  }[];
  // M21-T1: the forge's menu (owner-only, empty without one).
  upgrades?: { from: string; to: string; price: number; ability?: string }[];
  // M25-T2: the wilds' recruiting grounds.
  dwellings?: { pos: Pos; kind: string; stock: number; owner?: number }[];
  // M25-T1: the map's teachers — a stone pays once, an arena asks once.
  stones?: Pos[];
  arenas?: Pos[];
  arena_offer?: Pos | null;
  // M20-T3: the guard posts this seat has seen; a breached one is open ground.
  guard_posts?: { pos: Pos; breached: boolean; army: { kind: string; count: number }[] }[];
  // M20-T2: the chest this seat is being asked about (owner-only on the wire).
  chest_offer?: { pos: Pos; scrap: number; xp: number };
  // M20-T1: the mines this seat has seen; `owner` is null until somebody takes
  // one, and the amount is what it pays every day.
  mines?: { pos: Pos; resource: string; amount: number; owner: number | null }[];
  // M19-T4: the map spells this seat's hero knows, priced — the only source the
  // client has for the adventure HUD, so no spell name is hard-coded there.
  adventure_spells?: { name: string; school: string; cost: number; tile: boolean }[];
};

type BattleView = {
  round: number;
  winner: number | null;
  acting: string | null;
  acting_side: number | null;
  your_side: number;
  stacks: {
    kind: string;
    count: number;
    side: number;
    pos: Hex;
    speed: number;
    ranged: boolean;
    defending: boolean;
    hp?: number;
    hp_max?: number;
    atk_bonus?: number;
    def_bonus?: number;
    // M22-T1: the stack's spirits and fortune (the HUD's two badges).
    morale?: number;
    luck?: number;
    // M22-T3: what the creature does, in one word.
    ability?: string | null;
  }[];
  queue?: { kind: string; side: number }[];
  // M22-T2: a siege stands its wall on the board; a field battle has none.
  siege?: { level: number; walls: [Hex, number, number][]; towers: number } | null;
  // M12: your spell points and their cap (the price rides `your_spells` since M19-T1).
  your_mana?: number;
  your_mana_max?: number;
  can_cast?: boolean;
  // M19-T1: the casting side's book — name, school, level, price and aim.
  your_spells?: { kind: string; name: string; school: string; level: number; cost: number; target: string }[];
  // M32-T1: true only for a side that brought a hero — the seat may walk away.
  retreatable?: boolean;
};

const state = {
  ws: null as WebSocket | null,
  view: null as View | null,
  battle: null as BattleView | null,
  matchId: "",
  scene: null as Phaser.Scene | null,
  shootMode: false,
  // M12: the armed spell ("static_burst" | "overcharge"), null when disarmed.
  spellMode: null as string | null,
  // M19-T4: the armed ADVENTURE spell waiting for a map tile, null when none.
  mapSpell: null as string | null,
  receivedAt: 0,
  botMatch: false,
  dirtyMap: false,
  dirtyBattle: false,
  hover: null as { x: number; y: number } | null,
  impactAt: 0,
  inTown: false,
  audioOn: true,
  townScene: null as Phaser.Scene | null,
  townCards: [] as { x: number; y: number; w: number; h: number; name: string; clickable: boolean }[],
  // M15-T2: which town-screen tab (Halls/Dwellings/Forts) is showing.
  townTab: 0,
  townTabs: [] as { x: number; y: number; w: number; h: number; idx: number }[],
  // M16-T2: which page of the recruit panel is showing, and its arrows.
  recrPage: 0,
  recrPages: [] as { x: number; y: number; w: number; h: number; delta: number }[],
  townButtons: [] as { x: number; y: number; unit: string; delta: number }[],
  recr: {} as Record<string, number>,
  // M11-T2: garrison transfer — the shared stepper count and one row per stack.
  trCount: 1,
  trBtns: [] as { x: number; y: number; delta: number }[],
  trRows: [] as { x: number; y: number; w: number; h: number; kind: string; toGarrison: boolean; count: number }[],
  // M13-T3 camera: centred on the hero once per match, edge-scrolled after,
  // and parked at the origin while a battle owns the screen (the battle board
  // is drawn in world coordinates).
  camCentred: false,
  camParked: null as { x: number; y: number } | null,
  pointerInside: false,
  // M27-T3: which hero the map moves (a name, or null for the seat's first).
  activeHero: null as string | null,
  // M31-T4: the hero window is open (H, the top-bar chip or a click on it).
  heroCard: false,
};

function log(text: string): void {
  const el = document.getElementById("log")!;
  el.textContent = `${new Date().toLocaleTimeString()} · ${text}\n${el.textContent}`;
}

// ---- sound (M8-T2): CC0/CC-BY one-shots + ambience loop, see CREDITS.md ----
const SFX = {
  hit: "audio/hit.ogg",
  bell: "audio/bell.ogg",
  blip: "audio/blip.ogg",
  coin: "audio/coin.ogg",
  win: "audio/win.ogg",
  lose: "audio/lose.ogg",
} as const;

let lastHitAt = 0;

function sfx(key: keyof typeof SFX, volume = 0.5): void {
  if (!state.audioOn) return;
  const a = new Audio(SFX[key]);
  a.volume = volume;
  a.play().catch(() => {}); // autoplay policy: ignored before the first user gesture
}

let ambient: HTMLAudioElement | null = null;

function ambientOn(): void {
  if (ambient) return;
  const a = new Audio("audio/ambience.ogg");
  a.loop = true;
  a.volume = 0.22;
  a.muted = !state.audioOn;
  a.play().then(() => { ambient = a; }).catch(() => {}); // retried on the next user gesture
}

function registerAudioBtn(): void {
  const btn = document.getElementById("audioBtn");
  if (!btn) return;
  btn.onclick = () => {
    state.audioOn = !state.audioOn;
    btn.textContent = state.audioOn ? "♪ on" : "♪ off";
    if (ambient) ambient.muted = !state.audioOn;
    else if (state.audioOn) ambientOn();
  };
}

function send(payload: Record<string, unknown>): void {
  state.ws?.send(JSON.stringify({ protocol: 1, ...payload }));
}

/// M17-T3: the four skills as the panel and the pick show them, with the rank
/// as pips (filled to the rank, hollow to three).
const SKILL_LABEL: Record<string, string> = {
  logistics: "log",
  pathfinding: "path",
  scouting: "scout",
  mysticism: "myst",
};

function pips(rank: number): string {
  return "●".repeat(Math.max(0, Math.min(3, rank))) + "○".repeat(Math.max(0, 3 - rank));
}

function offerLabel(offer: Offer | undefined): string {
  if (!offer) return "?";
  return offer.kind === "skill"
    ? `${SKILL_LABEL[offer.skill] ?? offer.skill} ${pips(offer.rank)}`
    : offer.stat;
}

/// M17-T2: the level-up pick. A DOM overlay over the 576 px canvas (the canvas
/// hit test would fight a Phaser modal), keys 1/2 or a click. The server owns
/// the pair; the client only renders it and answers with the index.
function renderLevelUp(): void {
  const box = document.getElementById("levelupBox");
  if (!box) return;
  const v = state.view;
  const me = v?.players.find((p) => p.id === v.you);
  const hero = me?.hero ?? null;
  const offer = hero?.pending?.[0];
  if (!hero || !offer) {
    box.style.display = "none";
    return;
  }
  box.style.display = "flex";
  const title = document.getElementById("levelupTitle");
  if (title) title.textContent = `${hero.name} reached level ${offer.level} — pick one`;
  for (let i = 0; i < 2; i++) {
    const b = document.getElementById(`levelup${i}`);
    if (!b) continue;
    b.textContent = `${i + 1} · ${offerLabel(offer.options[i])}`;
    b.onclick = () => {
      send({ type: "levelup", pick: i });
      box.style.display = "none";
    };
  }
}

/// M20-T2: the chest question. It does NOT close on ESC — the pick is the
/// turn's action; the server keeps it waiting until the seat answers.
/// M28-T3: the goal and the clock, and the screen that says why it ended.
function renderGoal(): void {
  const line = document.getElementById("goalLine");
  const v = state.view;
  if (line) {
    const parts: string[] = [];
    if (v?.objective) parts.push(v.objective);
    if (v?.days_left !== null && v?.days_left !== undefined) parts.push(`${v.days_left} days left`);
    line.textContent = parts.join(" · ");
    line.style.display = parts.length ? "" : "none";
  }
  const over = document.getElementById("winBox");
  if (!over) return;
  if (v && v.winner !== null && v.winner !== undefined) {
    over.style.display = "flex";
    const title = document.getElementById("winTitle");
    if (title) {
      const youWon = v.winner === v.you;
      title.textContent = youWon ? "you won" : "you lost";
      title.style.color = youWon ? "#6ee7a8" : "#f87171";
    }
    const why = document.getElementById("winWhy");
    if (why) why.textContent = v.win_reason ?? "";
  } else {
    over.style.display = "none";
  }
}

function renderChest(): void {
  const box = document.getElementById("chestBox");
  if (!box) return;
  // M25-T1: the arena asks through the same two-button box — one question at a
  // time is all the map ever asks.
  const offer = state.view?.chest_offer;
  const arena = state.view?.arena_offer;
  if (!offer && !arena) {
    box.style.display = "none";
    return;
  }
  box.style.display = "flex";
  const title = document.getElementById("chestTitle");
  if (title) title.textContent = offer ? "a chest — pick one" : "an arena — pick a stat";
  const labels = offer
    ? [`+${offer.scrap} scrap`, `+${offer.xp} xp`]
    : ["+2 attack", "+2 defense"];
  for (let i = 0; i < 2; i++) {
    const b = document.getElementById(`chest${i}`);
    if (!b) continue;
    b.textContent = labels[i];
    b.onclick = () => {
      send(offer ? { type: "chest", pick: i } : { type: "arena", pick: i });
      box.style.display = "none";
    };
  }
}

document.addEventListener("keydown", (e) => {
  const box = document.getElementById("levelupBox");
  if (!box || box.style.display === "none") return;
  const pick = e.key === "1" ? 0 : e.key === "2" ? 1 : null;
  if (pick === null) return;
  send({ type: "levelup", pick });
  box.style.display = "none";
});

// M31-T4: the hero window's keys — H opens and closes it anywhere (map, town
// or battle), ESC closes it like every other panel. Typing in the match-id box
// must never toggle it. CAPTURE phase on window: this listener is registered
// before Phaser's keyboard manager, so an ESC that closes the card is consumed
// here and never also closes the town screen behind it.
window.addEventListener(
  "keydown",
  (e) => {
    if (e.target instanceof HTMLInputElement) return;
    if (e.key === "h" || e.key === "H") {
      state.heroCard = !state.heroCard;
      render();
    } else if (e.key === "Escape" && state.heroCard) {
      state.heroCard = false;
      render();
      e.stopPropagation();
    }
  },
  true,
);

function hud(): string {
  if (state.battle) return battleHud();
  const v = state.view;
  if (!v) return "waiting for a match…";
  const turn =
    v.current_player === v.you
      ? "YOUR TURN"
      : `p${v.current_player}${state.botMatch && v.current_player === 2 ? " (AI)" : ""}'s turn`;
  const left = Math.floor(Math.max(0, state.receivedAt + v.turn_seconds * 1000 - Date.now()) / 1000);
  const me = v.players.find((p) => p.id === v.you) ?? null;
  const hero = me?.hero;
  const army = hero?.army.map((s) => `${s.count} ${s.kind.slice(0, 3)}`).join(" · ") ?? "";
  const rank = hero ? ` · L${hero.level}` : "";
  const stock = me ? ` · scrap ${me.scrap} · cells ${me.cells} · comp ${me.components}${rank}${army ? ` · ${army}` : ""}` : "";
  const winner = v.winner ? ` · GAME OVER — p${v.winner} wins` : "";
  return `day ${v.day} · ${turn} (${left}s)${stock}${winner}`;
}

function battleHud(): string {
  const b = state.battle!;
  if (b.winner !== null) return `⚔ battle over — side ${b.winner} won`;
  const acting = b.acting ?? "?";
  const mine = b.acting_side === b.your_side ? " (yours)" : "";
  const mana = ` · mana ${b.your_mana ?? 0}/${b.your_mana_max ?? 0}`;
  const armed = state.spellMode ? ` · aiming ${state.spellMode}` : "";
  const mode = state.shootMode ? " · shoot mode" : " · click enemy=strike, empty hex=move";
  return `⚔ round ${b.round} · acting ${acting}${mine}${mana}${armed}${mode}`;
}

/// M19-T1: one button per spell in the hero's book, tinted by school.
const SCHOOL_TINT: Record<string, string> = {
  storm: "#7cc4ff",
  ember: "#ff9a5a",
  dust: "#d8c08a",
  tide: "#77d6c2",
};

function spellAimHint(target: string): string {
  switch (target) {
    case "enemy":
      return "click an enemy stack";
    case "friend":
      return "click a friendly stack";
    case "allEnemies":
    case "allFriends":
      return "click any hex — it hits the whole side";
    default:
      return "click any stack";
  }
}

function armSpell(spell: string, target: string): void {
  state.spellMode = state.spellMode === spell ? null : spell;
  log(state.spellMode ? `${spell}: ${spellAimHint(target)} (ESC cancels)` : `${spell} disarmed`);
  document.getElementById("turninfo")!.textContent = hud();
  render();
}

/// M19-T1: the bar is the SERVED book, rebuilt only when the book changes.
function spellButtonsRender(): void {
  const bar = document.getElementById("spellBar");
  const b = state.battle;
  if (!bar) return;
  const book = b?.your_spells ?? [];
  const want = book.map((s) => s.name).join(",");
  if (bar.dataset.book !== want) {
    bar.replaceChildren();
    for (const s of book) {
      const el = document.createElement("button");
      el.dataset.spell = s.name;
      el.title = `${s.name} · ${s.school} ${s.level} · ${s.cost} mana — ${spellAimHint(s.target)}`;
      el.style.color = SCHOOL_TINT[s.school] ?? "";
      el.onclick = () => armSpell(s.name, s.target);
      bar.append(el);
    }
    bar.dataset.book = want;
  }
  for (const el of Array.from(bar.querySelectorAll("button")) as HTMLButtonElement[]) {
    const s = book.find((x) => x.name === el.dataset.spell);
    if (!s) continue;
    const armed = state.spellMode === s.name;
    el.textContent = `${s.name} · ${s.cost}${armed ? " ✓" : ""}`;
    el.disabled = !b || b.can_cast === false || (b.your_mana ?? 0) < s.cost || b.winner !== null;
  }
}

/// M19-T4: the map-spell row. Its buttons come from the snapshot's
/// `adventure_spells`, so a spell the core adds shows up with no client edit.
function adventureHudRender(): void {
  const host = document.getElementById("spellHud");
  const v = state.view;
  if (!host) return;
  const book = v?.adventure_spells ?? [];
  const want = book.map((s) => `${s.name}:${s.cost}`).join(",");
  if (host.dataset.book !== want) {
    host.replaceChildren();
    for (const s of book) {
      const el = document.createElement("button");
      el.dataset.spell = s.name;
      el.style.color = SCHOOL_TINT[s.school] ?? "";
      el.title = `${s.name} · ${s.cost} mana — ${s.tile ? "click a map tile" : "casts now"}`;
      el.onclick = () => armMapSpell(s.name, s.tile);
      host.append(el);
    }
    host.dataset.book = want;
  }
  // M30-T3: the machines a hero carries, and the smith's offer while in town.
  const meHero = v?.players.find((p) => p.id === v?.you)?.hero;
  const machBar = document.getElementById("machineBar");
  if (machBar) {
    const held = meHero?.machines ?? [];
    const tw = v?.towns.find((t) => t.owner === v?.you);
    const smith = state.inTown && tw?.buildings.includes("blacksmith");
    const want = `${held.join(",")}|${smith}`;
    if (machBar.dataset.want !== want) {
      machBar.replaceChildren();
      for (const m of held) {
        const el = document.createElement("span");
        el.textContent = `⚙ ${m}`;
        el.style.color = "#c9a0ff";
        machBar.append(el);
      }
      if (smith) {
        for (const [kind, price] of [
          ["ballista", 1500],
          ["catapult", 1500],
        ] as [string, number][]) {
          if (held.includes(kind)) continue;
          const el = document.createElement("button");
          el.textContent = `buy ${kind} (${price}s)`;
          el.onclick = () => send({ type: "buymachine", kind });
          machBar.append(el);
        }
      }
      machBar.dataset.want = want;
    }
    machBar.style.display = held.length || smith ? "contents" : "none";
  }
  // M27-T3: the roster strip — one chip per hero, the active one gold.
  const strip = document.getElementById("heroStrip");
  if (strip) {
    const roster = (v?.players ?? [])
      .filter((p) => p.id === v?.you)
      .flatMap((p) => p.heroes ?? []);
    const want = roster.map((h) => `${h.name}:${h.movement_points}`).join(",");
    if (roster.length > 1 && strip.dataset.roster !== want) {
      strip.replaceChildren();
      for (const h of roster) {
        const el = document.createElement("button");
        el.dataset.hero = h.name;
        el.textContent = `${h.name} · L${h.level ?? 1} · ${h.movement_points}`;
        el.onclick = () => {
          state.activeHero = h.name;
          log(`${h.name} takes the map`);
          render();
        };
        strip.append(el);
      }
      strip.dataset.roster = want;
    }
    const show = roster.length > 1;
    strip.style.display = show ? "contents" : "none";
    for (const el of Array.from(strip.querySelectorAll("button")) as HTMLButtonElement[]) {
      const active = (state.activeHero ?? roster[0]?.name) === el.dataset.hero;
      el.style.color = active ? "#f5b942" : "";
      el.style.fontWeight = active ? "bold" : "";
    }
  }
  // M26-T2: the town's market — six ordered pairs at the core's 2:1 rate.
  const bar = document.getElementById("marketBar");
  if (bar) {
    const tw = v?.towns.find((t) => t.owner === v?.you);
    const open = state.inTown && tw?.buildings.includes("marketplace");
    if (open) {
      const pairs: [string, string][] = [];
      for (const give of ["scrap", "cells", "components"]) {
        for (const take of ["scrap", "cells", "components"]) {
          if (give !== take) pairs.push([give, take]);
        }
      }
      const want = pairs.map((p) => p.join(">")).join(",");
      if (bar.dataset.pairs !== want) {
        bar.replaceChildren();
        for (const [give, take] of pairs) {
          const el = document.createElement("button");
          el.dataset.give = give;
          el.dataset.take = take;
          el.textContent = `${give.slice(0, 3)}→${take.slice(0, 3)}`;
          el.title = `24 ${give} buy 12 ${take} (the core rules the rate)`;
          el.onclick = () =>
            send({ type: "trade", give, take, amount: 12 });
          bar.append(el);
        }
        bar.dataset.pairs = want;
      }
      bar.style.display = "contents";
    } else {
      bar.style.display = "none";
    }
  }
  // M25-T2: a dwelling this seat holds under its hero's feet offers a recruit.
  const mine = v?.players.find((p) => p.id === v?.you)?.hero;
  const dwell = (v?.dwellings ?? []).find(
    (d) => d.owner === v?.you && mine && d.pos.x === mine.pos.x && d.pos.y === mine.pos.y,
  );
  const dock = document.getElementById("dwellBtn") as HTMLButtonElement | null;
  if (dock) {
    if (dwell && (dwell.stock ?? 0) > 0) {
      dock.style.display = "";
      dock.textContent = `recruit 1 ${dwell.kind} (${dwell.stock})`;
      dock.onclick = () =>
        send({ type: "recruitat", pos: dwell.pos, count: 1 });
    } else {
      dock.style.display = "none";
      dock.onclick = null;
    }
  }
  const idle = !v || v.winner !== null || v.current_player !== v.you || state.battle !== null;
  for (const el of Array.from(host.querySelectorAll("button")) as HTMLButtonElement[]) {
    const armed = state.mapSpell === el.dataset.spell;
    el.textContent = `${el.dataset.spell?.replace(/_/g, " ")}${armed ? " ✓" : ""}`;
    el.disabled = idle;
  }
}

/// M19-T4: an aimed map spell waits for the next tile click; an unaimed one
/// (town portal) goes out right away.
function armMapSpell(spell: string, tile: boolean): void {
  if (!tile) {
    send({ type: "adventure", spell });
    return;
  }
  state.mapSpell = state.mapSpell === spell ? null : spell;
  log(state.mapSpell ? `${spell}: click a map tile (ESC cancels)` : `${spell} disarmed`);
  adventureHudRender();
}

function describe(events: Record<string, unknown>[]): string {
  const out: string[] = [];
  for (const e of events) {
    switch (e.type) {
      case "combatResolved":
        out.push(`⚔ combat: ${e.attacker_won ? "hero wins" : "hero lost"}`);
        sfx(e.attacker_won ? "win" : "lose", 0.6);
        break;
      case "pickedUp":
        out.push(`+${e.amount as number} ${String(e.resource)}`);
        sfx("coin");
        break;
      case "artifactFound":
        out.push(`+ ${artifactLook(String(e.artifact)).name}`);
        sfx("coin", 0.7);
        break;
      case "upgraded":
        out.push(`⇧ ${Number(e.count)} ${String(e.from)} → ${String(e.to)}`);
        sfx("coin", 0.8);
        break;
      case "guardPostBreached":
        out.push("⛓ the pass opens");
        sfx("win", 0.5);
        break;
      case "mineCaptured":
        out.push(`⛏ ${String(e.resource)} mine +${Number(e.amount)}/day`);
        sfx("coin", 0.9);
        break;
      case "spellLearned":
        // M19-T3: the guild's lesson — the only way a hero's book grows today.
        out.push(`+ spell ${String(e.spell).replace(/_/g, " ")}`);
        sfx("coin", 0.8);
        break;
      case "playerEliminated":
        out.push(`p${Number(e.player)} eliminated`);
        break;
      case "heroLeveledUp":
        out.push(`${String(e.hero)} reached level ${Number(e.level)}`);
        break;
      case "gameOver":
        out.push(`p${Number(e.winner)} wins!`);
        sfx("win", 0.6);
        break;
      case "encounterPending":
        out.push("⚔ battle starts");
        sfx("bell", 0.6);
        break;
      case "movementReset":
        out.push("new day");
        break;
      case "buildingBuilt":
        out.push(`${String(e.building)} finished in town`);
        sfx("coin", 0.6);
        break;
      case "growth":
        out.push(`+${Number(e.count)} ${String(e.kind)} in town`);
        sfx("coin", 0.4);
        break;
      case "townCaptured":
        out.push("town captured!");
        sfx("bell", 0.7);
        break;
      case "heroHired":
        out.push(`${String(e.hero)} rides for you`);
        sfx("blip", 0.6);
        break;
      default:
        break;
    }
  }
  for (const line of out) toast(line);
  return out.join(" · ");
}

// ---- HoMM-style top bar and event toasts (M6-T3) ----
function toast(text: string): void {
  const host = document.getElementById("toasts");
  if (!host) return;
  const card = document.createElement("div");
  card.className = "toast";
  card.textContent = text;
  host.append(card);
  while (host.children.length > 4) host.firstElementChild?.remove();
  setTimeout(() => card.classList.add("gone"), 1500);
  setTimeout(() => card.remove(), 2300);
}

function hudTopRender(): void {
  const v = state.view;
  if (!v) return;
  const set = (id: string, text: string): void => {
    const el = document.getElementById(id);
    if (el) el.textContent = text;
  };
  const me = v.players.find((p) => p.id === v.you);
  set("resScrap", `${me?.scrap ?? 0}`);
  set("resCells", `${me?.cells ?? 0}`);
  set("resComp", `${me?.components ?? 0}`);
  set("dayLabel", `Day ${v.day} · week ${Math.floor((v.day - 1) / 7) + 1}`);
  // M15-T3: a seat that lost its hero but still owns a town buys another.
  const hireBtn = document.getElementById("hireBtn") as HTMLButtonElement | null;
  if (hireBtn) {
    const ownsTown = v.towns.some((t) => t.owner === v.you);
    // M27-T3: a roster of three, so the button lives until the cap.
    const roster = me?.heroes?.length ?? (me?.hero ? 1 : 0);
    hireBtn.style.display = ownsTown && roster < 3 ? "" : "none";
  }
  const banner = document.getElementById("turnBanner");
  if (!banner) return;
  const b = state.battle;
  if (b) {
    // While a battle runs, the ACTING side owns the banner — the adventure
    // current player is meaningless mid-battle.
    if (b.winner !== null) {
      banner.classList.remove("mine");
      banner.textContent = "battle over";
    } else if (b.acting_side === b.your_side) {
      banner.classList.add("mine");
      banner.textContent = "YOUR TURN";
    } else {
      banner.classList.remove("mine");
      banner.textContent = "enemy acting";
    }
  } else if (v.winner) {
    banner.classList.remove("mine");
    banner.textContent = `GAME OVER — p${v.winner} wins`;
  } else if (v.current_player === v.you) {
    banner.classList.add("mine");
    banner.textContent = "YOUR TURN";
  } else {
    banner.classList.remove("mine");
    const opp = v.players.find((p) => p.id === v.current_player);
    banner.textContent = `${opp?.hero?.name ?? `p${v.current_player}`}${state.botMatch && v.current_player === 2 ? " (AI)" : ""}'s turn`;
  }
  const row = document.getElementById("armyRow");
  if (!row) return;
  const hero = me?.hero;
  if (!hero) {
    // A defeated hero must also clear the stale army chips.
    set("heroName", "no hero");
    set("mpChip", "—");
    set("statChip", "—");
    set("skillChip", "");
    const artRow = document.getElementById("artifactRow");
    if (artRow) artRow.style.display = "none";
    const spRowGone = document.getElementById("spellRow");
    if (spRowGone) spRowGone.style.display = "none";
    renderLevelUp();
    row.replaceChildren();
    return;
  }
  set("heroName", `${hero.name} · L${hero.level ?? 1}`);
  // M13-T2: the day's movement points (HoMM3 scale, the slowest stack's pace).
  set("mpChip", `${hero.movement_points}`);
  // M17-T1: the four primary stats, in HoMM3's own order.
  set(
    "statChip",
    `A${hero.attack ?? 0} D${hero.defense ?? 0} P${hero.power ?? 0} K${hero.knowledge ?? 0}`,
  );
  // M17-T3: learned skills with rank pips, hidden while the hero has none.
  const skills = hero.skills ?? [];
  const skillChip = document.getElementById("skillChip");
  if (skillChip) {
    skillChip.textContent = skills
      .map((s) => `${SKILL_LABEL[s.kind] ?? s.kind} ${pips(s.rank)}`)
      .join("  ");
    skillChip.style.display = skills.length ? "" : "none";
  }
  renderLevelUp();
  row.replaceChildren();
  for (const s of hero.army) {
    const chip = document.createElement("span");
    chip.className = "chip";
    const img = document.createElement("img");
    img.src = `sprites/${neutralSprite(s.kind)}.png`;
    img.alt = s.kind;
    const num = document.createElement("span");
    num.textContent = `${s.count}`;
    chip.append(img, num);
    // M21-T1: the forge's affordance — only while the hero is IN its town, and
    // only for a kind the snapshot's menu carries (never a client-side table).
    const up = (v.upgrades ?? []).find((u) => u.from === s.kind);
    const tw = v.towns.find((t) => t.owner === v.you);
    const inTown = tw && hero.pos.x === tw.pos.x && hero.pos.y === tw.pos.y;
    if (up && inTown) {
      const btn = document.createElement("button");
      btn.textContent = "⇧";
      btn.title = `upgrade to ${up.to} · ${up.price} scrap each`;
      btn.style.cssText = "font:inherit;font-size:11px;padding:0 4px;background:#243;color:#f5b942;border:1px solid #465;border-radius:4px;cursor:pointer";
      btn.onclick = () => send({ type: "upgrade", unit: s.kind, count: s.count });
      chip.append(btn);
    }
    row.append(chip);
  }
  // M18-T3: what the hero carries — one chip per artefact. The icon is a
  // placeholder crate tinted per kind; the tooltip carries name and effect.
  const artRow = document.getElementById("artifactRow");
  if (artRow) {
    artRow.replaceChildren();
    const carried = hero.artifacts ?? [];
    for (const kind of carried) {
      const look = artifactLook(kind);
      const chip = document.createElement("span");
      chip.className = "chip";
      chip.title = look.name;
      const img = document.createElement("img");
      img.src = "sprites/pile_cells.png"; // placeholder until the art pass
      img.alt = look.name;
      // A tinted glow, because the texture is shared with the resource piles.
      img.style.filter = `drop-shadow(0 0 3px #${look.tint.toString(16).padStart(6, "0")})`;
      const label = document.createElement("span");
      label.textContent = look.short;
      chip.append(img, label);
      artRow.append(chip);
    }
    artRow.style.display = carried.length ? "flex" : "none";
  }
  // M19-T3: the book. `HeroView.spells` is the client's only spell source, so a
  // guild-taught spell shows up here without the client naming any spell.
  const spRow = document.getElementById("spellRow");
  if (spRow) {
    spRow.replaceChildren();
    const book = hero.spells ?? [];
    for (const name of book) {
      const chip = document.createElement("span");
      chip.className = "chip";
      const label = document.createElement("span");
      label.textContent = name.replace(/_/g, " ");
      chip.title = name;
      chip.append(label);
      spRow.append(chip);
    }
    spRow.style.display = book.length ? "flex" : "none";
  }
}

// ---- town screen (M8-T1): a second scene layered over the map ----
const TOWN_BUILDINGS = {
  town_hall: { name: "Town Hall", cost: "500 scrap + 300 cells", short: "500s 300c", need: [] },
  city_hall: {
    name: "City Hall",
    cost: "800 scrap + 500 cells + 200 comp",
    short: "800s 500c 200m",
    need: ["town_hall"],
  },
  capital: {
    name: "Capital",
    cost: "1000 scrap + 800 cells + 300 comp",
    short: "1000s 800c 300m",
    need: ["city_hall"],
  },
  barracks: { name: "Barracks", cost: "400 scrap + 200 cells", short: "400s 200c", need: [] },
  marketplace: { name: "Market", cost: "500 scrap + 200 cells", short: "500s 200c", need: [] },
  blacksmith: {
    name: "Smith",
    cost: "800 scrap + 400 cells",
    short: "800s 400c",
    need: [],
  },
  foundry: {
    name: "Foundry",
    cost: "1200 scrap + 600 cells + 200 comp",
    short: "1200s 600c",
    need: [],
  },
  pit: { name: "Pit", cost: "1200 scrap + 600 cells + 200 comp", short: "1200s 600c", need: [] },
  arsenal: {
    name: "Arsenal",
    cost: "2000 scrap + 1000 cells + 400 comp",
    short: "2000s 1000c",
    need: ["foundry"],
  },
  spire: {
    name: "Spire",
    cost: "2000 scrap + 1000 cells + 400 comp",
    short: "2000s 1000c",
    need: ["pit"],
  },
  // M21-T2: the forge converts, it does not earn — it unlocks the upgrades.
  forge: {
    name: "Forge",
    cost: "600 scrap + 300 comp",
    short: "600s 300m",
    need: ["barracks"],
  },
  archery_range: {
    name: "Archery Range",
    cost: "600 scrap + 300 cells + 100 comp",
    short: "600s 300c 100m",
    need: ["barracks"],
  },
  kennel: {
    name: "Kennel",
    cost: "700 scrap + 400 cells",
    short: "700s 400c",
    need: ["barracks"],
  },
  den: {
    name: "Wolf Den",
    cost: "900 scrap + 500 cells + 150 comp",
    short: "900s 500c 150m",
    need: ["barracks"],
  },
  crypt: {
    name: "Crypt",
    cost: "900 scrap + 500 cells + 150 comp",
    short: "900s 500c 150m",
    need: ["barracks"],
  },
  fort: { name: "Fort", cost: "600 scrap + 400 cells", short: "600s 400c", need: [] },
  citadel: {
    name: "Citadel",
    cost: "1200 scrap + 800 cells + 300 comp",
    short: "1200s 800c 300m",
    need: ["fort"],
  },
  castle: {
    name: "Castle",
    cost: "2000 scrap + 1200 cells + 600 comp",
    short: "2000s 1200c 600m",
    need: ["citadel"],
  },
  // M19-T3: the guild chain — each tier raises the level of spell a visiting
  // hero can learn, so the three cards are three ceilings (M19-T3 issue).
  mage_guild: { name: "Mage Guild", cost: "400 scrap + 250 cells", short: "400s 250c", need: [] },
  mage_guild_2: {
    name: "Guild 2nd",
    cost: "800 scrap + 500 cells + 200 comp",
    short: "800s 500c 200m",
    need: ["mage_guild"],
  },
  mage_guild_3: {
    name: "Guild 3rd",
    cost: "1400 scrap + 900 cells + 400 comp",
    short: "1400s 900c 400m",
    need: ["mage_guild_2"],
  },
} as const;
type TownBuilding = keyof typeof TOWN_BUILDINGS;
// M15-T2: eight buildings do not fit one 576 px row, so the grid gets tabs.
const TOWN_TABS: { label: string; cards: TownBuilding[] }[] = [
  { label: "Halls", cards: ["town_hall", "city_hall", "capital", "marketplace"] },
  { label: "Dwellings", cards: ["barracks", "archery_range", "kennel", "den", "crypt"] },
  { label: "Forts", cards: ["fort", "citadel", "castle", "forge"] },
  { label: "Guilds", cards: ["mage_guild", "mage_guild_2", "mage_guild_3"] },
  // M29-T2: the fourth and fifth rungs have their own row.
  { label: "Works", cards: ["foundry", "pit", "arsenal", "spire", "blacksmith"] },
];

// M16-T2: the recruit panel reads the core's ladder — [level, growth, price] —
// and the dwelling that sells each kind, so it can page what the town can sell.
const UNIT_TIERS: Record<string, [number, number, number]> = {
  // M29-T2: rungs four and five.
  sentinels: [4, 4, 240],
  brutes: [4, 4, 240],
  wardens: [5, 2, 480],
  "hive lords": [5, 2, 480],
  riflemen: [1, 14, 30],
  raiders: [1, 14, 30],
  archers: [2, 9, 60],
  scavengers: [2, 9, 60],
  wolves: [3, 7, 120],
  ghouls: [3, 7, 120],
};

class TownScene extends Phaser.Scene {
  constructor() {
    super("town");
  }

  create(): void {
    state.townScene = this;
    this.input.on("pointerdown", (pointer: Phaser.Input.Pointer) => townClick(this, pointer.worldX, pointer.worldY));
    this.input.keyboard?.on("keydown-ESC", () => {
      // M31-T4: the hero window sits over the town; ESC belongs to whichever is
      // on top (Phaser's own keyboard manager runs before the DOM listener).
      if (state.heroCard) return;
      state.inTown = false;
      this.scene.stop("town");
    });
  }
}

function townSprite(name: string): SpriteKey {
  // M16-T1: kennel/den/crypt reuse existing dwelling textures until art exists.
  // M19-T3: the guild has no art yet either — it borrows the village hall.
  return name === "capital" || name === "city_hall"
    ? "town_capital"
    : name === "town_hall"
    ? "town_town_hall"
    : name === "barracks" || name === "den" || name === "forge" || name === "marketplace"
    || name === "foundry" || name === "pit" || name === "blacksmith"
    ? "town_barracks"
    : name === "archery_range" || name === "kennel"
    ? "town_archery_range"
    : "town_village_hall";
}

function enterTown(): void {
  state.inTown = true;
  state.recr = { riflemen: 1, raiders: 1, archers: 1, scavengers: 1, wolves: 1, ghouls: 1 };
  state.recrPage = 0;
  state.trCount = 1;
  state.townCards = [];
  if (state.scene) {
    // Phaser 4 boots only the first configured scene; launch on demand.
    const game = state.scene as Phaser.Scene;
    game.scene.launch("town");
    // M31-T2: the settlement must cover the adventure map, not sit under it.
    game.scene.bringToTop("town");
  }
}

function closeTown(town: Phaser.Scene): void {
  state.inTown = false;
  town.scene.stop("town");
}

function twRender(town: Phaser.Scene): void {
  if (!state.inTown) return;
  const v = state.view;
  if (!v) return;
  town.children.removeAll();
  town.add.rectangle(288, 288, 576, 576, 0x0d0c0a, 1).setDepth(-1).setName("tw:floor");
  // M9-T3: a settlement scene under the cards (async-loaded texture,
  // re-added per render like the rest of the screen — the texture is cached).
  // M31-T2: the settlement is the painted town itself, large and at dusk,
  // standing on the old ruined-city backdrop as ground.
  if (town.textures.exists("town_bg")) {
    town.add
      .image(288, 288, "town_bg")
      .setDisplaySize(TILE * 22.4, TILE * 16)
      .setAlpha(0.35)
      .setDepth(0)
      .setName("tw:bg");
  }
  if (town.textures.exists("art_town")) {
    const tw0 = v.towns.find((t) => t.owner === v.you);
    const frame = tw0?.buildings.includes("castle") ? 2 : tw0?.buildings.includes("citadel") ? 2 : 1;
    town.add
      .image(288, 150, "art_town", frame)
      .setDisplaySize(470, 470)
      .setOrigin(0.5, 0.5)
      .setTint(0xb9b3a6)
      .setAlpha(0.55)
      .setDepth(0)
      .setName("tw:town");
    const vig = town.add.graphics().setDepth(0).setName("tw:vignette");
    vig.fillStyle(0x0b0a08, 0.55);
    vig.fillRect(0, 0, 1000, 30);
    vig.fillRect(0, 30, 1000, 200);
  }
  state.townCards = [];
  state.townButtons = [];
  const tw = v.towns.find((t) => t.owner === v.you);
  const me = v.players.find((p) => p.id === v.you);
  if (!tw || !me || !me.hero || me.hero.pos.x !== tw.pos.x || me.hero.pos.y !== tw.pos.y) {
    // Leaving the tile (a rejected intent can move the hero) closes the screen.
    state.inTown = false;
    town.scene.stop("town");
    return;
  }
  // M15-T2: tabs keep the catalog inside 576 px — each tab's cards use the
  // M14-T1 grid (104 px cards, 112 px pitch).
  state.townTabs = [];
  const bar = town.add.graphics().setDepth(1).setName("tw:tabbar");
  bar.fillStyle(0x1b1914, 0.96);
  bar.fillRect(16, 170, 544, 24);
  bar.lineStyle(1, 0x5a5140, 1);
  bar.strokeRect(16, 170, 544, 24);
  TOWN_TABS.forEach((tab, idx) => {
    const active = (state.townTab ?? 0) === idx;
    if (active) {
      // A raised parchment tab for the one you are looking at.
      bar.fillStyle(0x3a352a, 1);
      bar.fillRect(18 + idx * 104, 171, 100, 22);
      bar.lineStyle(1, 0xf5b942, 1);
      bar.strokeRect(18 + idx * 104, 171, 100, 22);
    }
    town.add
      .text(26 + idx * 104, 176, tab.label, {
        color: active ? "#f5d68a" : "#a99f8c",
        fontSize: "11px",
      })
      .setDepth(2)
      .setName(`tw:tab:${idx}`);
    state.townTabs.push({ x: 22 + idx * 104, y: 170, w: 100, h: 22, idx });
  });
  const cards = TOWN_TABS[state.townTab ?? 0].cards;
  for (let i = 0; i < cards.length; i++) {
    const name = cards[i];
    const x = 22 + i * 112;
    const y = 44;
    const w = 104;
    const h = 122;
    const built = tw.buildings.includes(name);
    const isQueued = tw.queued === name;
    const spec = TOWN_BUILDINGS[name];
    const missing = spec.need.some((n) => !tw.buildings.includes(n));
    const affordable = canAfford(me, spec.cost);
    const clickable = !built && !isQueued && !missing && affordable && !tw.queued;
    const color = built ? 0x6ee7a8 : isQueued ? 0x6699ff : missing ? 0x666666 : affordable ? 0xf5b942 : 0x8a4444;
    const g = town.add.graphics().setDepth(1).setName(`tw:card:${name}`);
    // M31-T2: a stone slot — dark face, a lit top edge, a shadow under it — so a
    // row of cards reads as masonry instead of a grey table.
    g.fillStyle(0x0a0908, 0.55);
    g.fillRect(x + 3, y + 4, w, h);
    g.fillStyle(0x24211b, 0.97);
    g.fillRect(x, y, w, h);
    g.fillStyle(0x322e26, 1);
    g.fillRect(x, y, w, 5);
    g.lineStyle(2, color, 1);
    g.strokeRect(x, y, w, h);
    if (built && town.textures.exists("art_town")) {
      // The built slot shows the painted building, not the 32 px icon.
      const f = ["barracks", "archery_range", "kennel", "den"].includes(name)
        ? 0
        : ["mage_guild", "marketplace", "blacksmith", "forge"].includes(name)
          ? 1
          : 2;
      town.add
        .image(x + w / 2, y + 46, "art_town", f)
        .setDisplaySize(86, 86)
        .setDepth(1)
        .setAlpha(0.98)
        .setName(`tw:img:${name}`);
    } else if (built && town.textures.exists(townSprite(name))) {
      town.add
        .image(x + w / 2, y + 34, townSprite(name))
        .setDisplaySize(44, 44)
        .setDepth(1)
        .setName(`tw:img:${name}`);
    }
    town.add
      .text(x + 5, y + 62, spec.name, { color: "#f1e8d0", fontSize: "10px" })
      .setDepth(1)
      .setName(`tw:lbl:${name}`);
    town.add
      .text(x + 5, y + 78, spec.short, { color: "#aaa", fontSize: "9px" })
      .setDepth(1)
      .setName(`tw:cost:${name}`);
    town.add
      .text(x + 5, y + 98, built ? "✓ built" : isQueued ? "building" : missing ? `🔒 ${spec.need[0]}` : !tw.queued && affordable ? "▶ build" : tw.queued ? "queue busy" : "✗ too poor", { color: built ? "#6ee7a8" : isQueued ? "#99bbff" : missing ? "#888" : !tw.queued && affordable ? "#f5b942" : tw.queued ? "#99bbff" : "#d98", fontSize: "9px" })
      .setDepth(1)
      .setName(`tw:st:${name}`);
    if (clickable) state.townCards.push({ x, y, w, h, name, clickable: true });
  }
  town.add
    .text(30, 214, `Garrison: ${tw.garrison.map((g) => `${g.count} ${g.kind}`).join("; ") || "empty"}`, { color: "#8c8", fontSize: "11px" })
    .setDepth(1)
    .setName("tw:gar");
  // M14-T2: level, weekly growth and price mirror `unit_tier` in the core; the
  // growth shown is the fortification multiplier applied (M15-T2). M16-T2: the
  // panel pages three kinds at a time, so the whole ladder fits above the
  // transfer bar.
  const gpct = tw.buildings.includes("castle") ? 200 : tw.buildings.includes("citadel") ? 150 : 100;
  const grown = (base: number): number => Math.floor((base * gpct) / 100);
  // M24-T1: the CORE decides what this town sells (its faction's kinds whose
  // dwelling stands); the client no longer filters the ladder itself.
  const sellable = (tw.recruitable ?? []).filter((k) => k in UNIT_TIERS);
  const perPage = 3;
  const pages = Math.max(1, Math.ceil(sellable.length / perPage));
  const page = Math.min(Math.max(state.recrPage, 0), pages - 1);
  state.recrPage = page;
  // M14-T3: the dwelling pool bounds what a day can buy.
  const avail = (kind: string): number =>
    tw.available?.find((s) => s.kind === kind)?.count ?? 0;
  state.recrPages = [];
  if (sellable.length === 0) {
    town.add
      .text(30, 250, "no dwellings yet — build the barracks first", { color: "#888", fontSize: "11px" })
      .setDepth(1)
      .setName("tw:rnone");
  } else {
    town.add
      .text(300, 224, `${page + 1}/${pages}`, { color: "#aaa", fontSize: "10px" })
      .setDepth(1)
      .setName("tw:rpage");
    town.add
      .text(266, 222, "◀", { color: page > 0 ? "#f5b942" : "#555", fontSize: "13px" })
      .setDepth(1)
      .setName("tw:rprev");
    town.add
      .text(340, 222, "▶", { color: page < pages - 1 ? "#f5b942" : "#555", fontSize: "13px" })
      .setDepth(1)
      .setName("tw:rnext");
    state.recrPages.push({ x: 262, y: 218, w: 18, h: 18, delta: -1 });
    state.recrPages.push({ x: 336, y: 218, w: 18, h: 18, delta: 1 });
  }
  sellable.slice(page * perPage, page * perPage + perPage).forEach((unit, r) => {
    const [lvl, growth, price] = UNIT_TIERS[unit];
    const key = `unit_${unit}`;
    // 44 px pitch, 40 px boxes: three rows end at 372, clear of the transfer
    // bar title at 374.
    const y = 240 + r * 44;
    const g = town.add.graphics().setDepth(1).setName(`tw:row:${unit}`);
    g.fillStyle(0x161616, 0.92);
    g.fillRect(30, y, 380, 40);
    g.lineStyle(1, 0x465, 1);
    g.strokeRect(30, y, 380, 40);
    if (town.textures.exists(key as SpriteKey)) {
      town.add
        .image(58, y + 20, key as SpriteKey)
        .setDisplaySize(30, 30)
        .setDepth(1)
        .setName(`tw:rimg:${unit}`);
    }
    // M21-T2: with a forge up, the panel sells the promise too — the upgraded
    // name and price ride the snapshot's menu, never a table here.
    const up = (state.view?.upgrades ?? []).find((u) => u.from === unit);
    const label = up
      ? `${unit} · L${lvl} · ${grown(growth)}/wk · ${price} cells  ⇧ ${up.to} ${up.price}s${
          up.ability ? ` — ${up.ability}` : ""
        }`
      : `${unit} · L${lvl} · ${grown(growth)}/wk · ${price} cells`;
    town.add
      .text(86, y + 4, label, { color: "#ddd", fontSize: "11px" })
      .setDepth(1)
      .setName(`tw:rlb:${unit}`);
    town.add
      .text(86, y + 22, `${Math.min(state.recr[unit] || 1, avail(unit))} of ${avail(unit)}`, {
        color: avail(unit) > 0 ? "#f5b942" : "#d98",
        fontSize: "13px",
      })
      .setDepth(1)
      .setName(`tw:rn:${unit}`);
    town.add
      .text(152, y + 12, "−", { color: "#eee", fontSize: "16px" })
      .setDepth(1)
      .setName(`tw:btn:${unit}:minus`);
    town.add
      .text(252, y + 12, "+", { color: "#eee", fontSize: "16px" })
      .setDepth(1)
      .setName(`tw:btn:${unit}:plus`);
    const g2 = town.add.graphics().setDepth(1).setName(`tw:rbtn:${unit}`);
    g2.fillStyle(avail(unit) > 0 ? 0x243 : 0x222, 1);
    g2.fillRect(296, y + 6, 96, 26);
    g2.lineStyle(1, 0x465, 1);
    g2.strokeRect(296, y + 6, 96, 26);
    town.add
      .text(
        316,
        y + 13,
        avail(unit) > 0 ? `Recruit ×${Math.min(state.recr[unit] || 1, avail(unit))}` : "none left",
        { color: avail(unit) > 0 ? "#eee" : "#777", fontSize: "11px" },
      )
      .setDepth(1)
      .setName(`tw:rbtnlbl:${unit}`);
    state.townButtons.push({ x: 150, y: y + 8, unit, delta: -1 });
    state.townButtons.push({ x: 250, y: y + 8, unit, delta: 1 });
    state.townButtons.push({ x: 296, y: y + 6, unit, delta: 0 });
  });
  // M11-T2: garrison transfer bar — one stepper, click a stack to move it.
  state.trBtns = [];
  state.trRows = [];
  town.add
    .text(30, 374, "Garrison transfer · move", { color: "#ddd", fontSize: "11px" })
    .setDepth(1)
    .setName("tw:trt");
  town.add.text(196, 372, "−", { color: "#eee", fontSize: "16px" }).setDepth(1).setName("tw:trminus");
  town.add
    .text(222, 374, `${state.trCount}`, { color: "#f5b942", fontSize: "13px" })
    .setDepth(1)
    .setName("tw:trn");
  town.add.text(248, 372, "+", { color: "#eee", fontSize: "16px" }).setDepth(1).setName("tw:trplus");
  state.trBtns.push({ x: 192, y: 368, delta: -1 });
  state.trBtns.push({ x: 244, y: 368, delta: 1 });
  const groups: [string, { kind: string; count: number }[], boolean, number, string][] = [
    ["Army ▸ town", me.hero?.army ?? [], true, 30, "#f5b942"],
    ["Garrison ▸ hero", tw.garrison, false, 300, "#8c8"],
  ];
  for (const [label, stacks, toGarrison, x, color] of groups) {
    town.add
      .text(x, 392, label, { color: "#aaa", fontSize: "10px" })
      .setDepth(1)
      .setName(`tw:trh:${x}`);
    stacks.forEach((s, i) => {
      const ry = 408 + i * 20;
      const g = town.add.graphics().setDepth(1).setName(`tw:trr:${x}:${s.kind}`);
      g.fillStyle(0x1c1c1c, 0.92);
      g.fillRect(x, ry, 250, 18);
      g.lineStyle(1, toGarrison ? 0x7a5a12 : 0x2f5f2f, 1);
      g.strokeRect(x, ry, 250, 18);
      town.add
        .text(x + 6, ry + 3, `${s.count} ${s.kind}`, { color, fontSize: "11px" })
        .setDepth(1)
        .setName(`tw:trl:${x}:${s.kind}`);
      state.trRows.push({ x, y: ry, w: 250, h: 18, kind: s.kind, toGarrison, count: s.count });
    });
  }
  town.add
    .text(552, 6, "✕ close", { color: "#eee", fontSize: "11px" })
      .setDepth(1)
      .setName("tw:close");
}

function townClick(town: Phaser.Scene, wx: number, wy: number): void {
  if (!state.inTown) return;
  if (wx >= 540 && wx <= 592 && wy <= 24) {
    closeTown(town);
    return;
  }
  for (const t of state.townTabs) {
    if (wx >= t.x && wx <= t.x + t.w && wy >= t.y && wy <= t.y + t.h) {
      state.townTab = t.idx;
      sfx("blip");
      twRender(state.townScene ?? town);
      return;
    }
  }
  for (const c of state.townCards) {
    if (c.clickable && wx >= c.x && wx <= c.x + c.w && wy >= c.y && wy <= c.y + c.h) {
      sfx("blip");
      send({ type: "build", building: c.name });
      return;
    }
  }
  for (const b of state.trBtns) {
    if (wx >= b.x && wx <= b.x + 26 && wy >= b.y && wy <= b.y + 22) {
      const next = Math.max(1, state.trCount + b.delta);
      if (next !== state.trCount) {
        state.trCount = next;
        if (state.townScene) twRender(state.townScene);
      }
      return;
    }
  }
  for (const r of state.trRows) {
    if (wx >= r.x && wx <= r.x + r.w && wy >= r.y && wy <= r.y + r.h) {
      sfx("blip");
      // The server clamps too; sending the stack size keeps the UI honest.
      send({
        type: "garrisontransfer",
        to_garrison: r.toGarrison,
        unit: r.kind,
        count: Math.min(state.trCount, r.count),
      });
      return;
    }
  }
  for (const t of state.recrPages) {
    if (wx >= t.x && wx <= t.x + t.w && wy >= t.y && wy <= t.y + t.h) {
      state.recrPage = Math.max(0, state.recrPage + t.delta);
      sfx("blip");
      twRender(state.townScene ?? town);
      return;
    }
  }
  for (const b of state.townButtons) {
    if (wx >= b.x && wx <= b.x + 26 && wy >= b.y && wy <= b.y + 22 && b.delta !== 0) {
      const next = Math.min(availOf(b.unit), Math.max(1, (state.recr[b.unit] || 1) + b.delta));
      if (next !== state.recr[b.unit]) {
        state.recr[b.unit] = next;
        if (state.townScene) twRender(state.townScene);
      }
      return;
    }
    if (b.delta === 0 && wx >= b.x && wx <= b.x + 96 && wy >= b.y && wy <= b.y + 30) {
      const count = Math.min(state.recr[b.unit] || 1, availOf(b.unit));
      if (count < 1) return; // nothing in the dwelling: the button is dead
      sfx("blip");
      send({ type: "recruit", unit: b.unit, count });
      return;
    }
  }
}

/// M14-T3: what the own town's dwellings hold for `kind`, straight from the
/// last snapshot (the server owns the truth).
function availOf(kind: string): number {
  const v = state.view;
  if (!v) return 0;
  const t = v.towns.find((x) => x.owner === v.you);
  return t?.available?.find((s) => s.kind === kind)?.count ?? 0;
}

function canAfford(me: { scrap: number; cells: number; components: number }, cost: string): boolean {
  const parts: Record<string, number> = { scrap: 0, cells: 0, comp: 0 };
  const tokens = cost.match(/(\d+) (scrap|cells|comp)/g) ?? [];
  for (const t of tokens) {
    const m = t.match(/(\d+) (scrap|cells|comp)/)!;
    parts[m[2]] += Number(m[1]);
  }
  return me.scrap >= parts.scrap && me.cells >= parts.cells && me.components >= parts.comp;
}

// ---- sprites (CC0 Kenney; procedural fallback when a texture is missing) ----
const SPRITE_KEYS = [
  "terrain_clear",
  "terrain_clear_b",
  "terrain_rough",
  "terrain_rough_b",
  "terrain_blocked",
  "hero_avatar",
  "town_village_hall",
  "town_barracks",
  "town_town_hall",
  "town_capital",
  "town_archery_range",
  "pile_scrap",
  "pile_cells",
  "pile_components",
  "unit_raiders",
  "unit_riflemen",
  "unit_archers",
  "unit_wolves",
  "unit_scavengers",
  "unit_ghouls",
  "prop_tree_green",
  "prop_tree_orange",
  "prop_pine",
  "prop_cactus",
] as const;
type SpriteKey = (typeof SPRITE_KEYS)[number];
const MOVE_TWEEN_MS = 300;

// Battle count plate at the hex's bottom-right (the HoMM3 signature): a
// static per-stack plaque drawn once; the text updates per snapshot.
function ensurePlate(scene: Phaser.Scene, name: string, x: number, y: number): void {
  const ex = scene.children.getByName(name) as Phaser.GameObjects.Graphics | null;
  if (ex) {
    ex.clear();
    return;
  }
  // Depth 1 keeps the plaque over any late-landing sprite (falling back from
  // a rectangle to the real texture appends the image last). Warm parchment
  // brown, not near-black: the M31-T3 battle HUD is parchment, like the town's
  // cards (the numbers stay white — HoMM3's own plates are dark on the rim).
  const g = scene.add.graphics().setDepth(1).setName(name);
  g.fillStyle(0x3a2c1a, 0.94);
  g.fillRect(x, y, 16, 9);
  g.lineStyle(1, 0x8a6a2b, 1);
  g.strokeRect(x, y, 16, 9);
}

// ---- persistent map objects (M6-T1) ----
// Map entities are keyed persistent game objects reconciled in place per
// snapshot — never remove-all+repainted — so heroes tween instead of
// teleporting and vanished piles pop out. Depths: bg 0, overlays 5, text 6.
type MapSprite = Phaser.GameObjects.Image | Phaser.GameObjects.Rectangle;

function ensureSprite(
  scene: Phaser.Scene,
  name: string,
  cx: number,
  cy: number,
  key: SpriteKey,
  fallbackColor: number,
  size: number,
  tint = 0xffffff,
): MapSprite {
  const ex = scene.children.getByName(name) as MapSprite | null;
  if (ex) {
    if (ex.type === "Image") {
      const img = ex as Phaser.GameObjects.Image;
      if (img.texture.key !== key && scene.textures.exists(key)) img.setTexture(key);
      return ex;
    }
    if (!scene.textures.exists(key)) return ex;
    // Late texture arrival: replace the fallback rectangle with the real sprite.
    ex.destroy();
  }
  if (scene.textures.exists(key)) {
    return scene.add
      .image(cx, cy, key)
      .setDisplaySize(size, size)
      .setOrigin(0.5, 0.5)
      .setTint(tint)
      .setName(name)
      // M31-T1: painter's order — nearer (lower on screen) draws on top.
      .setDepth(cy);
  }
  return scene.add.rectangle(cx, cy, size, size, fallbackColor).setName(name);
}

function ensureText(
  scene: Phaser.Scene,
  name: string,
  x: number,
  y: number,
  content: string,
  color: string,
  size = 9,
): Phaser.GameObjects.Text {
  const ex = scene.children.getByName(name) as Phaser.GameObjects.Text | null;
  if (ex) {
    ex.setText(content);
    return ex;
  }
  return scene.add.text(x, y, content, { color, fontSize: `${size}px` }).setDepth(6).setName(name);
}

function popAndDestroy(scene: Phaser.Scene, o: { setData(k: string, v: unknown): void; getData(k: string): unknown; destroy(): void }): void {
  if (o.getData("dying")) return;
  o.setData("dying", true);
  // Kill any in-flight motion tween before the pop; a snapshot always wins.
  scene.tweens.killTweensOf(o);
  scene.tweens.add({
    targets: o,
    scale: 0.1,
    alpha: 0,
    duration: 180,
    ease: "Quad.easeIn",
    onComplete: () => o.destroy(),
  });
}

// Rising damage float over a hex (M7-T2): pure client-side feedback derived
// from the hp/count diff between consecutive battle snapshots. The delay
// waits out the in-flight lunge/projectile so damage lands ON impact.
function floatDelay(): number {
  return Math.max(0, state.impactAt - Date.now());
}

function damageFloat(scene: Phaser.Scene, x: number, y: number, text: string): void {
  // Nothing exists before the impact moment (Phaser applies tween `start`
  // values at creation, so a delayed tween would show alpha=1 early).
  const delay = floatDelay();
  const spawn = (): void => {
    const now = Date.now();
    if (now - lastHitAt > 120) {
      lastHitAt = now;
      sfx("hit", 0.4);
    }
    const t = scene.add
      .text(x, y, text, { color: "#ff6b6b", fontSize: "13px", fontStyle: "bold" })
      .setDepth(7);
    scene.tweens.add({
      targets: t,
      y: y - 26,
      alpha: 0,
      duration: 700,
      ease: "Sine.easeOut",
      onComplete: () => t.destroy(),
    });
  };
  if (delay > 0) scene.time.delayedCall(delay, spawn);
  else spawn();
}

// Ranged shot: a short streak crossing from the shooter to the clicked hex.
function fireProjectile(scene: Phaser.Scene, from: { x: number; y: number }, to: { x: number; y: number }): void {
  const proj = scene.add.graphics().setDepth(6);
  proj.lineStyle(2, 0xffd27a, 1);
  proj.lineBetween(-7, 0, 7, 0);
  proj.setPosition(from.x, from.y);
  proj.setRotation(Math.atan2(to.y - from.y, to.x - from.x));
  scene.tweens.add({
    targets: proj,
    x: to.x,
    y: to.y,
    duration: 280,
    ease: "Sine.easeIn",
    onComplete: () => proj.destroy(),
  });
}

function pileSprite(resource: string): SpriteKey {
  return resource === "scrap" ? "pile_scrap" : resource === "cells" ? "pile_cells" : "pile_components";
}

// M18-T3: an artefact is drawn with a PLACEHOLDER texture (a resource crate)
// until an art pass, told apart by its tint and its name. One table for the
// map, the panel and the tooltip, so the three surfaces cannot disagree.
const ARTIFACT_LOOK: Record<string, { name: string; short: string; tint: number }> = {
  swift_boots: { name: "swift boots · +300 movement a day", short: "boots", tint: 0x9dd3ff },
  oiled_blade: { name: "oiled blade · +1 attack, +1 defense", short: "blade", tint: 0xffd27a },
  charged_cell: { name: "charged cell · +4 spell points", short: "cell", tint: 0xc9a0ff },
};

function artifactLook(kind: string): { name: string; short: string; tint: number } {
  return ARTIFACT_LOOK[kind] ?? { name: kind, short: kind.slice(0, 5), tint: 0xc9a0ff };
}

// Neutrals render the sprite of their wire-declared kind; colors are per kind
// so the no-texture fallback still separates stack types (T2 #49).
function neutralSprite(kind: string): SpriteKey {
  return kind === "archers"
    ? "unit_archers"
    : kind === "wolves"
    ? "unit_wolves"
    : kind === "scavengers"
    ? "unit_scavengers"
    : kind === "ghouls"
    ? "unit_ghouls"
    : kind === "riflemen"
    ? "unit_riflemen"
    : "unit_raiders";
}

const NEUTRAL_FALLBACK: Record<string, number> = {
  raiders: 0xf87171,
  archers: 0x6ec7f5,
  wolves: 0xf0a35e,
  riflemen: 0x6ee7a8,
  scavengers: 0xd9b077,
  ghouls: 0x86efac,
};

// M9-T2 board dressing: a standing prop on every Nth clear tile. Pure
// decoration — never enters step_cost or blocks a route. Deterministic.
const PROPS: SpriteKey[] = ["prop_tree_green", "prop_tree_orange", "prop_pine", "prop_cactus"];

function propFor(x: number, y: number): SpriteKey | null {
  if ((x * 31 + y * 17) % 19 !== 0) return null;
  return PROPS[(x * 5 + y * 11) % PROPS.length];
}

// ---- map + battle scenes ----
function hexCenter(col: number, row: number): { x: number; y: number } {
  return {
    x: HEX_X0 + col * HEXW + (row % 2) * (HEXW / 2) + HEXW / 2,
    y: row * ROWH + BATTLE_TOP,
  };
}

// M31-T3: a POINTY-TOP hex of the field's own width — circumradius
// r = HEXW/sqrt(3), so the flat left/right vertices sit r*cos(30) = HEXW/2 from
// the centre and same-row hexes meet exactly (no background seams).
function hexPoints(cx: number, cy: number, scale = 1): { x: number; y: number }[] {
  const r = (HEXW / Math.sqrt(3)) * scale;
  const pts: { x: number; y: number }[] = [];
  for (let i = 0; i < 6; i++) {
    const a = (Math.PI / 180) * (60 * i - 90);
    pts.push({ x: cx + r * Math.cos(a), y: cy + r * Math.sin(a) });
  }
  return pts;
}

function hexDistance(a: Hex, b: Hex): number {
  // offset odd-r → axial cube distance
  const cube = (h: Hex) => {
    const x = h.col - (h.row - (h.row & 1 ? 1 : 0)) / 2;
    const z = h.row;
    return { x, z, y: -x - z };
  };
  const c1 = cube(a);
  const c2 = cube(b);
  return Math.max(Math.abs(c1.x - c2.x), Math.abs(c1.y - c2.y), Math.abs(c1.z - c2.z));
}

function hexAt(worldX: number, worldY: number): Hex | null {
  // The Voronoi cell of a regular honeycomb IS the hexagon, so the nearest
  // centre is the hex under the pointer — an axis-aligned box is not, and
  // resolved clicks near a tip to the wrong neighbour.
  let best: Hex | null = null;
  let bestD = Infinity;
  for (let row = 0; row < B_ROWS; row++) {
    for (let col = 0; col < B_COLS; col++) {
      const c = hexCenter(col, row);
      const d = (worldX - c.x) ** 2 + (worldY - c.y) ** 2;
      if (d < bestD) {
        bestD = d;
        best = { col, row };
      }
    }
  }
  const r = HEXW / Math.sqrt(3);
  return bestD <= r * r ? best : null;
}

function actingStack(b: BattleView): BattleView["stacks"][number] | null {
  // Identity is kind+side: two armies may field the same unit kind (hero vs hero).
  return b.stacks.find((s) => s.kind === b.acting && s.side === b.acting_side && s.count > 0) ?? null;
}

class GameScene extends Phaser.Scene {
  constructor() {
    super("game");
  }

  // Sprite loading is ASYNC and never blocks the scene boot (a hung sprite
  // host would otherwise stall create() forever): <img> with an 8s abort,
  // each texture added when it lands and the scene re-rendered.
  kickSpriteLoad(): void {
    for (const key of SPRITE_KEYS) {
      const img = new Image();
      img.onload = () => {
        if (!this.textures.exists(key)) this.textures.addImage(key, img);
        // A late texture landing must swap the drawn fallback shapes once.
        state.dirtyMap = true;
        state.dirtyBattle = true;
        render();
      };
      img.onerror = () => {
        /* the procedural fallback shapes stay in place */
      };
      const drop = setTimeout(() => {
        img.onload = null;
        img.src = "";
      }, 8000);
      img.addEventListener("load", () => clearTimeout(drop), { once: true });
      img.src = `sprites/${key}.png`;
    }
  }

  // M31-T1: the painted CC0 art (see CREDITS.md). Sheets arrive as spritesheets
  // so a town can pick a frame; a missing file leaves the fallback shapes.
  kickArtLoad(): void {
    const sheet = (key: string, file: string, frame: number): void => {
      const img = new Image();
      img.onload = () => {
        if (!this.textures.exists(key)) {
          this.textures.addSpriteSheet(key, img, {
            frameWidth: frame,
            frameHeight: frame,
          });
        }
        state.dirtyMap = true;
        render();
      };
      img.onerror = () => {};
      img.src = `art/${file}`;
    };
    // One row of three frames (village, town hall, capital), cropped and
    // downscaled from the pack's 768 px sheet: 418 KB instead of 8 MB.
    sheet("art_town", "town.png", 384);
    for (const n of [1, 2, 3, 4]) {
      const img = new Image();
      img.onload = () => {
        if (!this.textures.exists(`art_tree_${n}`)) {
          this.textures.addImage(`art_tree_${n}`, img);
        }
        state.dirtyMap = true;
        render();
      };
      img.onerror = () => {};
      img.src = `art/tree_${n}.png`;
    }
  }

  // M9-T3: full-size screen art (the town backdrop) loads the same async way.
  kickScreenLoad(): void {
    const img = new Image();
    img.onload = () => {
      if (!this.textures.exists("town_bg")) this.textures.addImage("town_bg", img);
      state.dirtyMap = true;
    };
    img.onerror = () => {};
    const drop = setTimeout(() => {
      img.onload = null;
      img.src = "";
    }, 8000);
    img.addEventListener("load", () => clearTimeout(drop), { once: true });
    img.src = "screens/town-bg.png";
  }

  create(): void {
    state.scene = this;
    this.kickSpriteLoad();
    this.kickScreenLoad();
    this.kickArtLoad();
    this.input.on("pointerdown", (pointer: Phaser.Input.Pointer) => {
      const b = state.battle;
      if (!b) {
        ambientOn(); // first user gesture may be a map click: start the loop
        if (state.inTown) return; // the town scene owns the pointer
        const v = state.view;
        if (!v || v.winner !== null || v.current_player !== v.you) return;
        const { x, y } = tileAt(pointer.worldX, pointer.worldY);
        if (state.mapSpell) {
          // M19-T4: an armed map spell owns this click; ESC disarms it.
          if (x >= 0 && y >= 0 && x < MAP && y < MAPH) {
            send({ type: "adventure", spell: state.mapSpell, target: { x, y } });
          }
          state.mapSpell = null;
          adventureHudRender();
          return;
        }
        if (x >= 0 && y >= 0 && x < MAP && y < MAPH) {
          const town = v.towns.find((t) => t.pos.x === x && t.pos.y === y);
          const me = v.players.find((p) => p.id === v.you);
          if (town && town.owner === v.you && me?.hero && me.hero.pos.x === x && me.hero.pos.y === y) {
            // Enter the town screen only when the hero is standing in town.
            enterTown(); // also launches the never-auto-booted town scene
            return;
          }
          // M27-T3: the ACTIVE hero walks; the core moves the hero the payload names.
          send({ type: "move", dest: { x, y }, hero: state.activeHero });
        }
        return;
      }
      battleClick(b, pointer.worldX, pointer.worldY);
    });
    // Hover steering (M6-T4): the arrow is advisory; the click path below is
    // byte-identical to before this slice.
    this.input.on("pointermove", (pointer: Phaser.Input.Pointer) => {
      // Battles own the pointer; no map hover while one runs.
      if (state.battle) {
        state.hover = null;
        return;
      }
      const { x, y } = tileAt(pointer.worldX, pointer.worldY);
      state.hover = x >= 0 && y >= 0 && x < MAP && y < MAPH ? { x, y } : null;
      redrawArrow();
    });
    // The canvas-leave signal is DOM-level (Phaser object-out is not it).
    this.game.canvas.addEventListener("mouseleave", () => {
      state.pointerInside = false;
      state.hover = null;
      redrawArrow();
    });
    this.game.canvas.addEventListener("mouseenter", () => {
      state.pointerInside = true;
    });
    // M12: ESC disarms an aimed spell (and shoot mode) without touching state.
    this.input.keyboard?.on("keydown-ESC", () => {
      if (!state.spellMode && !state.shootMode && !state.mapSpell) return;
      state.spellMode = null;
      state.shootMode = false;
      state.mapSpell = null;
      document.getElementById("turninfo")!.textContent = hud();
      render();
    });
    render();
  }

  // Edge scrolling (M13-T3): the pointer near the frame's edge walks the
  // camera; the camera's own bounds clamp it at the map's border.
  update(): void {
    if (!state.pointerInside || state.battle || state.inTown || !state.view) return;
    const cam = this.cameras.main;
    const p = this.input.activePointer;
    const w = this.scale.width;
    const h = this.scale.height;
    // The minimap owns the bottom-right corner: no edge scroll under it.
    if (p.x > w - 84 && p.y > h - 84) return;
    if (p.x < EDGE_PX) cam.scrollX -= EDGE_SPEED;
    else if (p.x > w - EDGE_PX) cam.scrollX += EDGE_SPEED;
    if (p.y < EDGE_PX) cam.scrollY -= EDGE_SPEED;
    else if (p.y > h - EDGE_PX) cam.scrollY += EDGE_SPEED;
  }
}

function battleClick(b: BattleView, wx: number, wy: number): void {
  if (b.winner !== null || b.acting_side !== b.your_side) return;
  const hex = hexAt(wx, wy);
  if (!hex) return;
  if (state.spellMode) {
    // M19-T1: the armed spell's TARGET CLASS decides who a click may hit.
    const spec = b.your_spells?.find((s) => s.name === state.spellMode);
    const aim = spec?.target ?? "enemy";
    const needsStack = aim === "enemy" || aim === "friend" || aim === "any";
    const target = b.stacks.find((s) => s.pos.col === hex.col && s.pos.row === hex.row && s.count > 0);
    if (!target && needsStack) {
      log("aim the spell at a stack");
      return;
    }
    const friendly = target ? target.side === b.your_side : false;
    if ((aim === "enemy" || aim === "allEnemies") && friendly) {
      log(`${state.spellMode} needs an enemy stack`);
      return;
    }
    if ((aim === "friend" || aim === "allFriends") && target && !friendly) {
      log(`${state.spellMode} needs a friendly stack`);
      return;
    }
    sfx("blip");
    send({ type: "battlespell", spell: state.spellMode, target: { col: hex.col, row: hex.row } });
    state.spellMode = null;
    document.getElementById("turninfo")!.textContent = hud();
    return;
  }
  const actor = actingStack(b);
  if (!actor) return;
  if (hex.col === actor.pos.col && hex.row === actor.pos.row) return; // own hex: no-op
  const target = b.stacks.find((s) => s.pos.col === hex.col && s.pos.row === hex.row && s.side !== actor.side && s.count > 0);
  if (target) {
    const dist = hexDistance(actor.pos, { col: hex.col, row: hex.row });
    const scene = state.scene;
    const img = scene
      ? (scene.children.getByName(`bst:${actor.kind}:${actor.side}:img`) as Phaser.GameObjects.Image | null)
      : null;
    if (dist === 1) {
      if (img && scene) {
        // Melee lunge: strike hex and straight back (~250ms each way).
        const home = hexCenter(actor.pos.col, actor.pos.row);
        const tgt = hexCenter(hex.col, hex.row);
        scene.tweens.killTweensOf(img);
        state.impactAt = Date.now() + 250;
        scene.tweens.add({
          targets: img,
          x: tgt.x,
          y: tgt.y,
          duration: 250,
          ease: "Quad.easeIn",
          onComplete: () => {
            if (!img.active) return;
            scene.tweens.add({ targets: img, x: home.x, y: home.y, duration: 250, ease: "Quad.easeOut" });
          },
        });
      }
      send({ type: "battlestrike", target: { col: hex.col, row: hex.row } });
    } else if (actor.ranged && state.shootMode) {
      if (scene) {
        // A ranged stack with an adjacent enemy MUST melee — the server will
        // reject the shot, so no projectile flies.
        const locked = b.stacks.some(
          (s) => s.count > 0 && s.side !== actor.side && hexDistance(s.pos, actor.pos) === 1,
        );
        state.impactAt = Date.now() + 280;
        if (!locked) fireProjectile(scene, hexCenter(actor.pos.col, actor.pos.row), hexCenter(hex.col, hex.row));
      }
      send({ type: "battleshoot", target: { col: hex.col, row: hex.row } });
    } else log("too far to strike — walk closer first (or use shoot mode)");
    return;
  }
  send({ type: "battlemove", dest: { col: hex.col, row: hex.row } });
}

// ---- fog of war + camera (M13-T3) ----
// Three paint states out of two server facts: the remembered `seen` bitmap
// decides never-seen vs explored, and "visible right now" is the same Chebyshev
// radius the core uses around our own hero and town.
function fogTier(v: View, x: number, y: number): 0 | 1 | 2 {
  if (v.seen && v.seen[x * MAP + y] !== "1") return 0;
  const me = v.players.find((p) => p.id === v.you);
  // M17-T3: scouting widens the HERO's ring, exactly like the core's `seen`
  // writer; the town keeps its own five tiles.
  const centres: { pos: Pos; reach: number }[] = [];
  if (me?.hero) {
    const rank = me.hero.skills?.find((s) => s.kind === "scouting")?.rank ?? 0;
    centres.push({ pos: me.hero.pos, reach: HERO_SIGHT + rank });
  }
  const town = v.towns.find((t) => t.owner === v.you);
  if (town) centres.push({ pos: town.pos, reach: HERO_SIGHT });
  const near = centres.some(
    (c) => Math.max(Math.abs(c.pos.x - x), Math.abs(c.pos.y - y)) <= c.reach,
  );
  return near ? 2 : 1;
}

function drawFog(scene: Phaser.Scene, v: View): void {
  const fog = scene.children.getByName("map:fog") as Phaser.GameObjects.Graphics | null;
  if (!fog) return;
  fog.clear();
  for (let x = 0; x < MAP; x++) {
    for (let y = 0; y < MAPH; y++) {
      const tier = fogTier(v, x, y);
      if (tier === 2) continue;
      const c = tileCentre(x, y);
      fog.fillStyle(0x000000, tier === 0 ? 0.86 : 0.42);
      fog.fillPoints(
        tileDiamond(c.x, c.y, 1).map((p) => new Phaser.Math.Vector2(p.x, p.y)),
        true,
      );
    }
  }
}

/// Clamps the camera to the map and centres it on a tile (minimap clicks).
function centreOnTile(x: number, y: number): void {
  const scene = state.scene;
  if (!scene) return;
  const cam = scene.cameras.main;
  const pad = ISO_W * 10;
  cam.setBounds(-pad, -pad, worldW() + pad * 2, worldH() + pad * 2);
  const c = tileCentre(x, y);
  cam.centerOn(c.x, c.y);
}

// ---- minimap (M13-T3): 72px of fog-aware overview, click to centre ----
const MINI_TERRAIN: Record<string, [string, string]> = {
  // [explored, visible]
  ".": ["#1a1d17", "#3d4a33"],
  "=": ["#241c11", "#5c4626"],
  r: ["#2a2114", "#6b532b"],
  x: ["#0a0a0a", "#141414"],
};

function drawMinimap(): void {
  const el = document.getElementById("minimap") as HTMLCanvasElement | null;
  const v = state.view;
  if (!el) return;
  const ctx = el.getContext("2d");
  if (!ctx || !v) return;
  const px = el.width / MAP;
  const py = el.height / MAPH;
  ctx.clearRect(0, 0, el.width, el.height);
  const terrain = v.terrain ?? "";
  for (let x = 0; x < MAP; x++) {
    for (let y = 0; y < MAPH; y++) {
      const tier = fogTier(v, x, y);
      if (tier === 0) continue; // black background IS never-seen
      const pair = MINI_TERRAIN[terrain[x * MAP + y] ?? "."] ?? MINI_TERRAIN["."];
      ctx.fillStyle = tier === 2 ? pair[1] : pair[0];
      ctx.fillRect(x * px, y * py, Math.ceil(px), Math.ceil(py));
    }
  }
  const dot = (p: Pos, colour: string): void => {
    ctx.fillStyle = colour;
    ctx.fillRect(p.x * px, p.y * py, Math.max(2, px), Math.max(2, py));
  };
  for (const t of v.towns) dot(t.pos, t.owner === v.you ? "#8a6a2b" : "#5a3a1b");
  for (const p of v.players) if (p.hero) dot(p.hero.pos, p.id === v.you ? "#f5b942" : "#f87171");
  // The camera's own window, so the overview says where you are looking.
  const cam = state.scene?.cameras.main;
  if (cam) {
    ctx.strokeStyle = "#e8e0c8";
    ctx.lineWidth = 1;
    ctx.strokeRect(
      (cam.scrollX / worldW()) * el.width,
      (cam.scrollY / worldH()) * el.height,
      (cam.width / worldW()) * el.width,
      (cam.height / worldH()) * el.height,
    );
  }
}

function drawMap(): void {
  const scene = state.scene;
  const v = state.view;
  if (!scene || !v) return;
  let bg = scene.children.getByName("map:bg") as Phaser.GameObjects.Graphics | null;
  let line = scene.children.getByName("map:line") as Phaser.GameObjects.Graphics | null;
  if (!bg || !line || state.dirtyMap) {
    // Full rebuild only after a battle repaint, a new match, or a late texture
    // landing; otherwise entities reconcile in place across snapshots.
    killBoardPulse(scene);
    scene.children.removeAll();
    state.dirtyMap = false;
    bg = scene.add.graphics().setDepth(0).setName("map:bg");
    // M31-T1: the void is dark earth, not nothing — a diamond world inside a
    // rectangular camera otherwise reads as a floating green island.
    bg.fillStyle(0x12100c, 1);
    bg.fillRect(-ISO_W * 6, -ISO_W * 6, worldW() + ISO_W * 12, worldH() + ISO_W * 12);
    // M31-T1: sprites order by screen y (painter's algorithm in iso), so the
    // overlays sit above every possible sprite depth.
    line = scene.add.graphics().setDepth(1e6 + 1).setName("map:line");
    scene.add.graphics().setDepth(1e6 + 2).setName("map:arrow");
    // Fog sits above the sprites and below the overlays: it dims remembered
    // ground and blacks out what this seat has never seen (M13-T3).
    scene.add.graphics().setDepth(1e6).setName("map:fog");
    // Terrain: '.' clear, '=' rough, 'r' road, 'x' blocked (row-major x-then-y, index x*MAP+y).
    const terrain = v.terrain ?? "";
    for (let x = 0; x < MAP; x++) {
      for (let y = 0; y < MAPH; y++) {
        const mark = terrain[x * MAP + y] ?? ".";
        const c = tileCentre(x, y);
        // M31-T1: a painted-looking diamond, lit from the north-west. The two
        // shades per terrain come from the tile's own hash, so the ground has
        // texture without an atlas.
        const shade = (x * 7 + y * 13) % 3;
        const ground =
          mark === "x"
            ? [0x0d0d0d, 0x101010, 0x0b0b0b]
            : mark === "r"
              ? [0x6d5c3c, 0x74633f, 0x665538]
              : mark === "="
                ? [0x4a3f28, 0x554930, 0x3f3521]
                : [0x3b4531, 0x46503a, 0x303a29];
        bg.fillStyle(ground[shade], 1);
        bg.fillPoints(
          tileDiamond(c.x, c.y).map((p) => new Phaser.Math.Vector2(p.x, p.y)),
          true,
        );
        // A darker south-east lip gives every tile an edge without a stroke.
        bg.lineStyle(1, 0x000000, 0.18);
        bg.strokePoints(
          tileDiamond(c.x, c.y).map((p) => new Phaser.Math.Vector2(p.x, p.y)),
          true,
        );
        const occupied =
          v.towns.some((t) => t.pos.x === x && t.pos.y === y) ||
          v.piles.some((p) => p.pos.x === x && p.pos.y === y) ||
          v.neutrals.some((n) => n.pos.x === x && n.pos.y === y);
        // M31-T1: painted dead trees on clear ground, never on an entity's tile.
        if (mark === "." && !occupied && (x * 31 + y * 17) % 11 === 0) {
          const n = 1 + ((x * 3 + y * 5) % 4);
          if (scene.textures.exists(`art_tree_${n}`)) {
            const img = scene.add
              .image(c.x, c.y - 6, `art_tree_${n}`)
              .setOrigin(0.5, 0.94)
              .setDisplaySize(ISO_W * 0.78, ISO_W * 0.78)
              .setName(`prop:${x},${y}`);
            img.setDepth(c.y);
          }
        }
      }
    }
  }
  if (!line) return;
  reconcileMap(scene, v, line);
  drawFog(scene, v);
  drawMinimap();
  redrawArrow();
}

// ---- steering arrow (M6-T4) ----
// Advisory weighted route on the snapshot terrain: same point costs as the
// core (clear 100, rough 125 - or 115/110/105 with pathfinding - road 75, a
// diagonal 141%, no corner cutting), so the arrow's reachability is truthful.
// Never authoritative; in a tie it may draw a different but equally cheap route.
const STEP_COST: Record<string, number> = { "=": 125, r: 75 };
// M17-T3: the core's PATHFINDING_ROUGH, mirrored (index = rank - 1).
const PATHFINDING_ROUGH = [115, 110, 105];

function hoverPath(v: View, goal: { x: number; y: number }): { path: Pos[]; cost: number } | null {
  const hero = v.players.find((p) => p.id === v.you)?.hero;
  if (!hero) return null;
  const pathfinding = hero.skills?.find((s) => s.kind === "pathfinding")?.rank ?? 0;
  const terrain = v.terrain ?? "";
  // M18-T3: artefacts are NOT obstacles — the walk picks one up in stride, so
  // this list must never learn about them.
  const occupied = (x: number, y: number): boolean =>
    v.neutrals.some((n) => n.pos.x === x && n.pos.y === y) ||
    (v.players.some((p) => p.hero && p.id !== v.you && p.hero.pos.x === x && p.hero.pos.y === y) ?? false);
  // Mirror core's routing: enemy towns are unnenterable, not even mid-route.
  const enemyTown = (x: number, y: number): boolean =>
    v.towns.some((t) => t.owner !== v.you && t.pos.x === x && t.pos.y === y);
  const passable = (x: number, y: number, isGoal: boolean): boolean =>
    terrain[x * MAP + y] !== "x" && !enemyTown(x, y) && (!occupied(x, y) || isGoal);
  const price = (x: number, y: number): number => {
    const mark = terrain[x * MAP + y] ?? ".";
    if (mark === "=" && pathfinding > 0) {
      return PATHFINDING_ROUGH[Math.min(pathfinding, 3) - 1];
    }
    return STEP_COST[mark] ?? 100;
  };
  const key = (p: { x: number; y: number }): string => `${p.x},${p.y}`;
  const start = { x: hero.pos.x, y: hero.pos.y };
  const goalKey = key(goal);
  const dist = new Map<string, number>([[key(start), 0]]);
  const prev = new Map<string, string>();
  const heap: { c: number; x: number; y: number }[] = [];
  const push = (n: { c: number; x: number; y: number }): void => {
    heap.push(n);
    for (let i = heap.length - 1; i > 0; ) {
      const up = (i - 1) >> 1;
      if (heap[up].c <= heap[i].c) break;
      [heap[up], heap[i]] = [heap[i], heap[up]];
      i = up;
    }
  };
  const pop = (): { c: number; x: number; y: number } => {
    const top = heap[0];
    const last = heap.pop()!;
    if (heap.length) {
      heap[0] = last;
      for (let i = 0; ; ) {
        const l = i * 2 + 1;
        let m = i;
        if (l < heap.length && heap[l].c < heap[m].c) m = l;
        if (l + 1 < heap.length && heap[l + 1].c < heap[m].c) m = l + 1;
        if (m === i) break;
        [heap[m], heap[i]] = [heap[i], heap[m]];
        i = m;
      }
    }
    return top;
  };
  push({ c: 0, x: start.x, y: start.y });
  while (heap.length > 0) {
    const cur = pop();
    const curKey = key(cur);
    if (cur.c > (dist.get(curKey) ?? Infinity)) continue;
    if (curKey === goalKey) break;
    for (const [dx, dy] of [
      [1, 0],
      [-1, 0],
      [0, 1],
      [0, -1],
      [1, 1],
      [1, -1],
      [-1, 1],
      [-1, -1],
    ] as const) {
      const nx = cur.x + dx;
      const ny = cur.y + dy;
      if (nx < 0 || ny < 0 || nx >= MAP || ny >= MAPH) continue;
      const isGoal = nx === goal.x && ny === goal.y;
      if (!passable(nx, ny, isGoal)) continue;
      const diagonal = dx !== 0 && dy !== 0;
      if (
        diagonal &&
        !passable(cur.x + dx, cur.y, false) &&
        !passable(cur.x, cur.y + dy, false)
      ) {
        continue; // no corner cutting, exactly like the core
      }
      const base = price(nx, ny);
      const cost = cur.c + (diagonal ? Math.floor((base * 141) / 100) : base);
      const k = `${nx},${ny}`;
      if (cost < (dist.get(k) ?? Infinity)) {
        dist.set(k, cost);
        prev.set(k, curKey);
        push({ c: cost, x: nx, y: ny });
      }
    }
  }
  const total = dist.get(goalKey);
  if (total === undefined) return null;
  const path: Pos[] = [];
  let cur: { x: number; y: number } = goal;
  while (!(cur.x === start.x && cur.y === start.y)) {
    path.push(cur);
    const [px, py] = prev.get(key(cur))!.split(",").map(Number);
    cur = { x: px, y: py };
  }
  path.push(start);
  return { path: path.reverse(), cost: total };
}

function redrawArrow(): void {
  const scene = state.scene;
  const v = state.view;
  if (!scene || !v) return;
  const arrow = scene.children.getByName("map:arrow") as Phaser.GameObjects.Graphics | null;
  if (!arrow) return;
  arrow.clear();
  if (!state.hover || state.battle || v.winner !== null || v.current_player !== v.you) return;
  const hero = v.players.find((p) => p.id === v.you)?.hero;
  if (!hero || (state.hover.x === hero.pos.x && state.hover.y === hero.pos.y)) return;
  const centreOf = (p: { x: number; y: number }) => tileCentre(p.x, p.y);
  const path = hoverPath(v, state.hover);
  const pts = (path?.path ?? [hero.pos, state.hover]).map(centreOf);
  const color = path && path.cost <= hero.movement_points ? 0xffffff : 0xcc5544;
  arrow.lineStyle(4, color, 1);
  arrow.strokePoints(
    pts.map((p) => new Phaser.Math.Vector2(p.x, p.y)),
    false,
  );
  if (pts.length >= 2) {
    const a = pts[pts.length - 2];
    const b = pts[pts.length - 1];
    const ang = Math.atan2(b.y - a.y, b.x - a.x);
    const wing = 7;
    arrow.fillStyle(color, 1);
    arrow.fillTriangle(
      b.x + Math.cos(ang) * wing,
      b.y + Math.sin(ang) * wing,
      b.x + Math.cos(ang + 2.4) * wing,
      b.y + Math.sin(ang + 2.4) * wing,
      b.x + Math.cos(ang - 2.4) * wing,
      b.y + Math.sin(ang - 2.4) * wing,
    );
  }
}

function reconcileMap(scene: Phaser.Scene, v: View, line: Phaser.GameObjects.Graphics): void {
  const centre = (x: number, y: number) => tileCentre(x, y);
  const want = {
    pile: new Set<string>(),
    artifact: new Set<string>(),
    mine: new Set<string>(),
    stone: new Set<string>(),
    dwell: new Set<string>(),
    guard: new Set<string>(),
    neu: new Set<string>(),
    town: new Set<string>(),
    hero: new Set<string>(),
  };

  for (const found of v.artifacts ?? []) {
    // M18-T3: its own prefix so a taken artefact pops (the pile arm is separate).
    const k = `artifact:${found.pos.x},${found.pos.y}`;
    want.artifact.add(`${k}:img`);
    const c = centre(found.pos.x, found.pos.y);
    ensureSprite(scene, `${k}:img`, c.x, c.y, "pile_cells", 0xc9a0ff, 20, artifactLook(found.kind).tint);
    ensureText(scene, `${k}:txt`, c.x - 14, c.y - 6, artifactLook(found.kind).short, "#d7c4ff", 8);
    want.artifact.add(`${k}:txt`);
  }

  for (const pile of v.piles) {
    const k = `pile:${pile.pos.x},${pile.pos.y}`;
    want.pile.add(`${k}:img`);
    want.pile.add(`${k}:txt`);
    const c = centre(pile.pos.x, pile.pos.y);
    ensureSprite(scene, `${k}:img`, c.x, c.y, pileSprite(pile.resource), COL.pile, 20);
    ensureText(scene, `${k}:txt`, c.x + 10, c.y - 6, `${pile.amount}`, "#6ee7a8");
  }
  for (const mine of v.mines ?? []) {
    // M20-T1: its own prefix — the pile arm pops whatever it drops, and a mine
    // is never taken off the map.
    const k = `mine:${mine.pos.x},${mine.pos.y}`;
    want.mine.add(`${k}:img`);
    want.mine.add(`${k}:txt`);
    const c = centre(mine.pos.x, mine.pos.y);
    // The pile texture stands in until mine art exists; the owner tints it.
    const tint = mine.owner === null ? 0x8a8a8a : mine.owner === 1 ? 0xf5b942 : 0x6ec7f5;
    ensureSprite(scene, `${k}:img`, c.x, c.y, pileSprite(mine.resource), tint, 22);
    ensureText(scene, `${k}:txt`, c.x + 11, c.y - 6, `${mine.amount}`, "#c9c9c9", 8);
  }
  for (const d of v.dwellings ?? []) {
    // M25-T2: its own prefix; a taken dwelling shows its owner's tint and stock.
    const k = `dwell:${d.pos.x},${d.pos.y}`;
    want.dwell.add(`${k}:img`);
    want.dwell.add(`${k}:txt`);
    const c = centre(d.pos.x, d.pos.y);
    const tint = d.owner === undefined ? 0x8a8a8a : d.owner === 1 ? 0xf5b942 : 0x6ec7f5;
    ensureSprite(scene, `${k}:img`, c.x, c.y, neutralSprite(d.kind), tint, 24);
    ensureText(
      scene,
      `${k}:txt`,
      c.x + 11,
      c.y - 6,
      d.owner === undefined ? "⚔" : `${d.stock}`,
      d.owner === undefined ? "#f87171" : "#c9c9c9",
      8,
    );
  }
  for (const stone of v.stones ?? []) {
    // M25-T1: its own prefix — a stone the seat has drunk from is not shipped.
    const k = `stone:${stone.x},${stone.y}`;
    want.stone.add(`${k}:img`);
    want.stone.add(`${k}:txt`);
    const c = centre(stone.x, stone.y);
    ensureSprite(scene, `${k}:img`, c.x, c.y, "pile_cells", 0x9ad0ff, 20);
    ensureText(scene, `${k}:txt`, c.x + 10, c.y - 6, "✎", "#9ad0ff", 9);
  }
  for (const arena of v.arenas ?? []) {
    const k = `arena:${arena.x},${arena.y}`;
    want.stone.add(`${k}:img`);
    want.stone.add(`${k}:txt`);
    const c = centre(arena.x, arena.y);
    ensureSprite(scene, `${k}:img`, c.x, c.y, "town_barracks", 0xd08a5a, 22);
    ensureText(scene, `${k}:txt`, c.x + 10, c.y - 6, "⚔", "#f5b942", 9);
  }
  for (const post of v.guard_posts ?? []) {
    // M20-T3: its own prefix, like the mines — a breach dims it, it never pops.
    const k = `guard:${post.pos.x},${post.pos.y}`;
    want.guard.add(`${k}:img`);
    want.guard.add(`${k}:txt`);
    const c = centre(post.pos.x, post.pos.y);
    // A town building stands in as the wall until post art exists.
    ensureSprite(scene, `${k}:img`, c.x, c.y, "town_village_hall", post.breached ? 0x555555 : 0xc9a05a, 24);
    const men = post.army.reduce((n, s) => n + s.count, 0);
    ensureText(scene, `${k}:txt`, c.x + 11, c.y - 6, post.breached ? "open" : `${men}`, post.breached ? "#888" : "#e0c080", 8);
  }
  for (const stack of v.neutrals) {
    const k = `neu:${stack.pos.x},${stack.pos.y}`;
    want.neu.add(`${k}:img`);
    want.neu.add(`${k}:txt`);
    const c = centre(stack.pos.x, stack.pos.y);
    ensureSprite(scene, `${k}:img`, c.x, c.y, neutralSprite(stack.kind), NEUTRAL_FALLBACK[stack.kind] ?? COL.stack, 22);
    ensureText(scene, `${k}:txt`, c.x + 11, c.y - 6, `${stack.count}`, "#f87171");
  }
  for (const t of v.towns) {
    const k = `town:${t.pos.x},${t.pos.y}`;
    const tc = tileCentre(t.pos.x, t.pos.y);
    // M31-T1: a town is a PAINTED building standing on its diamond, not a 32 px
    // icon. The tier picks the frame; the owner's colour is a faint tint.
    const tier = t.buildings.includes("capital")
      ? "town_capital"
      : t.buildings.includes("town_hall")
      ? "town_town_hall"
      : "town_village_hall";
    want.town.add(`${k}:img`);
    want.town.add(`${k}:txt`);
    const owner = t.owner === 1 ? 0xffe2a8 : 0xaad8ff;
    if (scene.textures.exists("art_town")) {
      const frame = t.buildings.includes("capital")
        ? 2
        : t.buildings.includes("town_hall")
        ? 1
        : 0;
      const key = `${k}:img`;
      const pre = scene.children.getByName(key) as Phaser.GameObjects.Image | null;
      const mark = `${frame}:${t.owner}`;
      if (!pre || pre.getData("art") !== mark) {
        pre?.destroy();
        const shadow = scene.add.graphics().setDepth(tc.y - 1).setName(`${key}:shadow`);
        shadow.fillStyle(0x000000, 0.35);
        shadow.fillEllipse(tc.x, tc.y + 4, ISO_W * 0.9, ISO_H * 0.55);
        scene.add
          // Measured, not guessed: the painted building's visible base sits at
          // 94 % of its 768 px cell, so that is the origin that plants it on the
          // tile's south vertex.
          .image(tc.x, tc.y + ISO_H * 0.55, "art_town", frame)
          .setOrigin(0.5, 0.94)
          .setDisplaySize(ISO_W * 1.7, ISO_W * 1.7)
          .setTint(owner)
          .setDepth(tc.y + 1)
          .setData("art", mark)
          .setName(key);
      }
    } else {
      ensureSprite(scene, `${k}:img`, tc.x, tc.y - 8, tier, 0x8a6a2b, 46, owner);
    }
    if (t.buildings.includes("barracks")) {
      want.town.add(`${k}:badge:barracks`);
      ensureSprite(scene, `${k}:badge:barracks`, tc.x + 22, tc.y + 14, "town_barracks", 0x8a6a2b, 16);
    }
    if (t.buildings.includes("archery_range")) {
      want.town.add(`${k}:badge:archery_range`);
      ensureSprite(scene, `${k}:badge:archery_range`, tc.x + 6, tc.y + 18, "town_archery_range", 0x8a6a2b, 16);
    }
    ensureText(
      scene,
      `${k}:txt`,
      tc.x - 8,
      tc.y + 6,
      `${t.garrison.reduce((n, s) => n + s.count, 0)}`,
      "#eee",
      11,
    );
  }
  for (const p of v.players) {
    if (!p.hero) continue;
    const k = `hero:${p.id}`;
    want.hero.add(`${k}:img`);
    want.hero.add(`${k}:txt`);
    const c = centre(p.hero.pos.x, p.hero.pos.y);
    const pre = scene.children.getByName(`${k}:img`);
    const total = p.hero.army.reduce((n, s) => n + s.count, 0);
    const img = ensureSprite(
      scene,
      `${k}:img`,
      c.x,
      c.y,
      "hero_avatar",
      p.id === 1 ? COL.p1 : COL.p2,
      24,
      p.id === 1 ? 0xffd27a : 0x9dd3ff,
    );
    const txt = ensureText(scene, `${k}:txt`, c.x - 10, c.y - 6, `${total}`, "#111", 10);
    const targetKey = `${c.x},${c.y}`;
    if (pre) {
      // Retween only when the destination CHANGED: repeated snapshots agreeing
      // with the tween's target must not restart it (the hero finishes moving).
      if (img.getData("mto") !== targetKey) {
        img.setData("mto", targetKey);
        scene.tweens.killTweensOf([img, txt]);
        scene.tweens.add({ targets: img, x: c.x, y: c.y, duration: MOVE_TWEEN_MS, ease: "Sine.easeInOut" });
        scene.tweens.add({ targets: txt, x: c.x - 10, y: c.y - 6, duration: MOVE_TWEEN_MS, ease: "Sine.easeInOut" });
      }
    } else {
      img.setData("mto", targetKey);
    }
  }

  // Orphans: entities the snapshot no longer contains. Piles pop out (they are
  // what a hero picks up); neutrals/heroes/towns are torn down plainly.
  for (const o of scene.children.list.slice()) {
    const n = o.name;
    if (!n || n === "map:bg" || n === "map:line" || n.startsWith("terr:")) continue;
    if (n.startsWith("pile:")) {
      if (!want.pile.has(n)) popAndDestroy(scene, o);
    } else if (n.startsWith("artifact:")) {
      // A taken artefact pops; its label dies with it (no tween on text).
      if (!want.artifact.has(n)) {
        if (n.endsWith(":img")) popAndDestroy(scene, o);
        else o.destroy();
      }
    } else if (n.startsWith("guard:")) {
      if (!want.guard.has(n)) o.destroy();
    } else if (n.startsWith("mine:")) {
      if (!want.mine.has(n)) o.destroy();
    } else if (n.startsWith("neu:")) {
      if (!want.neu.has(n)) o.destroy();
    } else if (n.startsWith("town:")) {
      if (!want.town.has(n)) o.destroy();
    } else if (n.startsWith("hero:")) {
      if (!want.hero.has(n)) o.destroy();
    }
  }

  // Overlay rings live on the shared depth-5 graphics, cleared + redrawn.
  line.clear();
  for (const t of v.towns) {
    const tc = tileCentre(t.pos.x, t.pos.y);
    line.lineStyle(2, v.current_player === t.owner ? 0xffffff : 0x333333, 1);
    line.strokePoints(
      tileDiamond(tc.x, tc.y, 2).map((p) => new Phaser.Math.Vector2(p.x, p.y)),
      true,
    );
  }
  for (const p of v.players) {
    if (!p.hero) continue;
    const c = centre(p.hero.pos.x, p.hero.pos.y);
    line.lineStyle(2, v.current_player === p.id ? 0xffffff : 0x555555, 1);
    line.strokeCircle(c.x, c.y, 13);
  }
}

function drawBattle(): void {
  const scene = state.scene;
  const b = state.battle;
  if (!scene || !b) return;
  if (!scene.children.getByName("btl:bg") || state.dirtyBattle) {
    // The board builds once per battle (or again after a late texture
    // landing): ground + grid are static; stacks reconcile in place
    // afterwards (M7-T1). The wipe also clears the adventure map's objects —
    // drawMap rebuilds them when the battle ends.
    killBoardPulse(scene);
    scene.children.removeAll();
    state.dirtyBattle = false;
    state.hover = null;
    battlePrev.clear();
    const W = B_COLS * TILE + TILE;
    const H = BATTLE_TOP + B_ROWS * ROWH + 76;
    const bg = scene.add.graphics().setDepth(0).setName("btl:bg");
    bg.fillStyle(0x12100c, 1);
    bg.fillRect(0, 0, W, H);
    // Ground: the encounter's own terrain class, painted per hex (M31-T3) —
    // one muted palette per class, three shades picked by the hex's own hash,
    // and a lit north-west facet, so the field stops reading as the 32 px
    // grass icon tiled 165 times.
    const hero = state.view?.players.find((p) => p.id === state.view?.you)?.hero;
    const mark = hero ? ((state.view?.terrain ?? "")[hero.pos.x * MAP + hero.pos.y] ?? ".") : ".";
    const ground =
      mark === "="
        ? [0x54472f, 0x5e5136, 0x4a3e29]
        : mark === "x"
        ? [0x3a3a35, 0x43443d, 0x31322d]
        : [0x4a5a33, 0x53643a, 0x42512c];
    const field = scene.add.graphics().setDepth(0).setName("btl:ground");
    for (let row = 0; row < B_ROWS; row++) {
      for (let col = 0; col < B_COLS; col++) {
        const c = hexCenter(col, row);
        const outline = hexPoints(c.x, c.y).map((p) => new Phaser.Math.Vector2(p.x, p.y));
        const h = col * 7 + row * 13;
        field.fillStyle(ground[h % 3], 1);
        field.fillPoints(outline, true);
        // Lit north-west facet.
        field.fillStyle(0xffffff, 0.06);
        field.fillPoints(
          hexPoints(c.x - 1, c.y - 2, 0.82).map((p) => new Phaser.Math.Vector2(p.x, p.y)),
          true,
        );
        // Ground grain: two deterministic specks per hex, so the field reads as
        // trodden earth instead of flat colour.
        field.fillStyle(0x000000, 0.1);
        field.fillEllipse(c.x - 8 + (h % 5) * 3, c.y - 4 + (h % 4) * 3, 7, 3);
        field.fillStyle(0xffffff, 0.05);
        field.fillEllipse(c.x + 5 - (h % 3) * 3, c.y + 3 + (h % 5) * 2, 6, 3);
        field.lineStyle(1, 0x000000, 0.22);
        field.strokePoints(outline, true);
      }
    }
    scene.add.graphics().setDepth(5).setName("btl:line");
    // A stone lip around the plinth, the same brown the DOM frame uses, so the
    // board reads as a battlefield laid into the screen (M31-T3).
    bg.lineStyle(3, 0x6b532b, 1);
    bg.strokeRect(1.5, 1.5, W - 3, H - 3);
    bg.lineStyle(1, 0x2a2014, 1);
    bg.strokeRect(5, 5, W - 10, H - 10);
  }
  reconcileBattle(scene, b);
}

// Previous battle snapshot, per stack — the basis for damage floats and
// move detection; cleared when a fresh board builds.
const battlePrev = new Map<string, { hp?: number; count: number; pos: { col: number; row: number } }>();

function reconcileBattle(scene: Phaser.Scene, b: BattleView): void {
  // Diff against the previous snapshot FIRST (before battlePrev is replaced).
  const diffs = new Map<string, { posChanged: boolean }>();
  for (const s of b.stacks) {
    const k = `bst:${s.kind}:${s.side}`;
    const prev = battlePrev.get(k);
    if (!prev) {
      diffs.set(k, { posChanged: false });
      continue;
    }
    const hpDelta = prev.hp !== undefined ? prev.hp - (s.hp ?? 0) : prev.count - s.count;
    diffs.set(k, { posChanged: prev.pos.col !== s.pos.col || prev.pos.row !== s.pos.row });
    if (hpDelta > 0) {
      const c = hexCenter(s.pos.col, s.pos.row);
      damageFloat(scene, c.x - 10, c.y - 18, `-${hpDelta}`);
    }
  }
  // Stacks REMOVED outright (wiped from the view) float from their last hex.
  for (const [k, prev] of battlePrev) {
    if (b.stacks.some((st) => `bst:${st.kind}:${st.side}` === k)) continue;
    const c = hexCenter(prev.pos.col, prev.pos.row);
    damageFloat(scene, c.x - 10, c.y - 18, `-${prev.hp ?? prev.count}`);
  }
  battlePrev.clear();
  const want = new Set<string>();
  for (const s of b.stacks) {
    const k = `bst:${s.kind}:${s.side}`;
    // Dead stacks leave the board (the orphan scan fades their sprite out).
    if (s.count === 0) continue;
    want.add(`${k}:img`);
    want.add(`${k}:plate`);
    want.add(`${k}:plate:txt`);
    if (s.ranged) want.add(`${k}:mark`);
    const c = hexCenter(s.pos.col, s.pos.row);
    const d = diffs.get(k)!;
    if (d.posChanged) {
      // Slide to the new hex (ending exactly on the snapshot position);
      // hex-bound plates and marks snap instantly — the newer snapshot wins
      // over any in-flight tween.
      for (const suffix of [":plate", ":plate:txt", ":mark"]) {
        const o = scene.children.getByName(`${k}${suffix}`);
        if (o) o.destroy();
      }
      const sliding = scene.children.getByName(`${k}:img`) as Phaser.GameObjects.Image | null;
      if (sliding) {
        scene.tweens.killTweensOf(sliding);
        scene.tweens.add({ targets: sliding, x: c.x, y: c.y, duration: 300, ease: "Sine.easeInOut" });
      }
    }
    const mine = s.side === b.your_side;
    const img = ensureSprite(
      scene,
      `${k}:img`,
      c.x,
      c.y,
      neutralSprite(s.kind),
      mine ? COL.p1 : COL.p2,
      64,
      mine ? 0xffd27a : 0x9dd3ff,
    ).setOrigin(0.5, 0.82); // tall units STAND on the hex (pitch 32 caps up top)
    // A late-landing texture rises above the rings; a fallback rectangle must
    // stay UNDER the depth-5 overlay or it hides its own ring, hp strip and count.
    if (img.type === "Image") img.setDepth(c.y);
    // M31-T3: a stand shadow under every stack, so a creature twice the hex
    // reads as standing on it. It is created where the sprite stands NOW and
    // tweens with it on a move — recreating it at the destination left the
    // sliding creature footless and an oval behind.
    want.add(`${k}:shadow`);
    let sh = scene.children.getByName(`${k}:shadow`) as Phaser.GameObjects.Graphics | null;
    if (!sh) {
      sh = scene.add.graphics().setDepth(c.y - 1).setName(`${k}:shadow`);
      sh.fillStyle(0x000000, 0.32);
      sh.fillEllipse(0, 0, 38, 12);
      sh.setPosition(img.x, img.y + 3);
    }
    if (d.posChanged) {
      scene.tweens.killTweensOf(sh);
      sh.setDepth(c.y - 1);
      scene.tweens.add({ targets: sh, x: c.x, y: c.y + 3, duration: 300, ease: "Sine.easeInOut" });
    }
    // HoMM3 count plate at the hex's bottom-right.
    ensurePlate(scene, `${k}:plate`, c.x + 6, c.y + 9);
    // M12: a buffed stack carries an upward arrow next to its count; M19-T2 adds
    // the defense mark (a shield when hardened, a down arrow when softened).
    // M22-T1: spirits and fortune ride the same plate — ⇈ eager, ⇊ shaken, 🍀 lucky.
    const marks = `${s.atk_bonus ? "↑" : ""}${s.def_bonus ? (s.def_bonus > 0 ? "⛨" : "↓") : ""}${
      (s.morale ?? 0) > 0 ? "⇈" : (s.morale ?? 0) < 0 ? "⇊" : ""
    }${(s.luck ?? 0) > 0 ? "🍀" : (s.luck ?? 0) < 0 ? "✖" : ""}${s.ability ? "•" : ""}`;
    ensureText(
      scene,
      `${k}:plate:txt`,
      c.x + 8,
      c.y + 10,
      `${s.count}${marks}`,
      "#fff",
      9,
    );
    if (s.ranged) ensureText(scene, `${k}:mark`, c.x - 4, c.y - 16, "→", "#eee", 8);
  }
  for (const o of scene.children.list.slice()) {
    const n = o.name;
    if (!n || !n.startsWith("bst:") || n === "bst:pulse") continue;
    if (!want.has(n)) {
      // Fading sprite, instantaneous counters: all of it is snapshot truth.
      if (n.endsWith(":img")) popAndDestroy(scene, o);
      else o.destroy();
    }
  }
  // Per-snapshot state on the shared overlay: defense rings and the hp strip
  // (which stays EXACTLY as pinned by the #36 review: 16px wide, 3px tall,
  // scaled by the stack's OWN deployment pool, one pixel min while alive).
  const line = scene.children.getByName("btl:line") as Phaser.GameObjects.Graphics;
  if (!line) return;
  line.clear();
  for (const s of b.stacks) {
    // Dead stacks draw neither ring nor strip.
    if (s.count === 0) continue;
    const c = hexCenter(s.pos.col, s.pos.row);
    const mine = s.side === b.your_side;
    line.lineStyle(
      2,
      s.defending
        ? 0x8ac5ff
        : s.def_bonus
        ? s.def_bonus > 0
          ? 0x9ad0ff
          : 0xff8a8a
        : s.atk_bonus
        ? 0x6ee7a8
        : mine
        ? 0xffd27a
        : 0x111111,
      1,
    );
    line.strokeCircle(c.x, c.y, 15);
    if ((s.hp ?? 0) > 0) {
      const scale = (s.hp_max && s.hp_max > 0 ? s.hp_max : s.hp) ?? 1;
      const w = Math.min(16, Math.max(1, Math.round((16 * (s.hp ?? 0)) / scale)));
      line.fillStyle(0x111111, 1);
      line.fillRect(c.x - 8, c.y + 5, 16, 3);
      line.fillStyle(0x6ee7a8, 1);
      line.fillRect(c.x - 8, c.y + 5, w, 3);
    }
  }
  // M22-T2: the wall and the towers. Same overlay line object as the rings, so
  // a snapshot redraws them together and no stale stone survives.
  if (b.siege) {
    for (const [pos, hp, hp_max] of b.siege.walls) {
      const c = hexCenter(pos.col, pos.row);
      if (hp > 0) {
        line.fillStyle(0x6b6459, 1);
        line.fillRect(c.x - 14, c.y - 10, 28, 20);
        line.lineStyle(1, 0x3a352e, 1);
        line.strokeRect(c.x - 14, c.y - 10, 28, 20);
        // the segment's own crack bar
        const w = Math.max(1, Math.round((24 * hp) / (hp_max || 1)));
        line.fillStyle(0x1a1a1a, 1);
        line.fillRect(c.x - 12, c.y + 7, 24, 2);
        line.fillStyle(0xd8c48a, 1);
        line.fillRect(c.x - 12, c.y + 7, w, 2);
      } else {
        // a breached segment reads as rubble, not stone
        line.fillStyle(0x4a463f, 0.55);
        line.fillRect(c.x - 12, c.y + 4, 24, 4);
      }
    }
    for (let i = 0; i < b.siege.towers; i++) {
      const c = hexCenter(13, 3 - i * 2);
      line.fillStyle(0x8a6f3a, 1);
      line.fillRect(c.x - 6, c.y - 14, 12, 16);
      line.fillStyle(0xf5b942, 1);
      line.fillRect(c.x - 2, c.y - 18, 4, 4);
    }
  }
  // Exactly one pulsing ring, attached to the acting stack; a newer snapshot
  // replaces it (the pulse tween dies with its object).
  const prev = scene.children.getByName("bst:pulse");
  const actingKey = b.acting !== null && b.winner === null ? `bst:${b.acting}:${b.acting_side}` : null;
  if (prev && (!actingKey || prev.getData("for") !== actingKey)) {
    scene.tweens.killTweensOf(prev);
    prev.destroy();
  }
  if (actingKey && !scene.children.getByName("bst:pulse")) {
    const s = b.stacks.find((st) => st.kind === b.acting && st.side === b.acting_side && st.count > 0);
    if (s) {
      const c = hexCenter(s.pos.col, s.pos.row);
      const pulse = scene.add.graphics().setDepth(2).setName("bst:pulse");
      pulse.lineStyle(3, 0xffffff, 1);
      pulse.strokeCircle(0, 0, 18);
      pulse.setPosition(c.x, c.y);
      pulse.setData("for", actingKey);
      scene.tweens.add({ targets: pulse, alpha: 0.25, duration: 450, yoyo: true, repeat: -1, ease: "Sine.easeInOut" });
    }
  }
  // Round queue strip below the board: rebuilt per snapshot (state-only),
  // the acting entry highlighted gold.
  for (const o of scene.children.list.slice()) {
    if (o.name?.startsWith("bq:")) o.destroy();
  }
  (b.queue ?? []).forEach((entry, i) => {
    const x = 10 + i * 30;
    const y = BATTLE_TOP + B_ROWS * ROWH + 10;
    const me = entry.side === b.your_side;
    const isActing = b.acting === entry.kind && b.acting_side === entry.side;
    const plate = scene.add.graphics().setDepth(2).setName(`bq:${i}`);
    plate.fillStyle(0x2a2014, 0.95);
    plate.fillRect(x, y, 22, 22);
    plate.lineStyle(2, isActing ? 0xf5b942 : me ? 0xc9a05a : 0x4a3b22, 1);
    plate.strokeRect(x, y, 22, 22);
    if (scene.textures.exists(neutralSprite(entry.kind))) {
      scene.add
        .image(x + 11, y + 11, neutralSprite(entry.kind))
        .setDisplaySize(16, 16)
        .setTint(me ? 0xffd27a : 0x9dd3ff)
        .setDepth(2)
        .setName(`bq:${i}:img`);
    }
    scene.add
      .text(x + 17, y + 12, `${(b.stacks.find((st) => st.kind === entry.kind && st.side === entry.side) || { count: "?" }).count}`, { color: "#fff", fontSize: "9px" })
      .setDepth(2)
      .setName(`bq:${i}:n`);
  });
  for (const s of b.stacks) {
    battlePrev.set(`bst:${s.kind}:${s.side}`, {
      hp: s.hp,
      count: s.count,
      pos: { col: s.pos.col, row: s.pos.row },
    });
  }
}

function killBoardPulse(scene: Phaser.Scene): void {
  // A removed-and-forgotten pulse keeps its repeating tween alive forever.
  const pulse = scene.children.getByName("bst:pulse");
  if (pulse) scene.tweens.killTweensOf(pulse);
}

// ---- battle hero panels + round queue strip (M7-T3) ----
function battlePanelsRender(): void {
  const v = state.view;
  const b = state.battle;
  const host = document.getElementById("panelMine");
  const opp = document.getElementById("panelOpp");
  if (!host || !opp) return;
  if (!v || !b) {
    host.style.display = "none";
    opp.style.display = "none";
    return;
  }
  host.style.display = "flex";
  opp.style.display = "flex";
  const sides = [
    { el: host, player: v.players.find((p) => p.id === v.you) },
    {
      el: opp,
      player: v.players.find((p) => p.id !== v.you),
    },
  ];
  for (const { el, player } of sides) {
    const name = el.querySelector(".pname") as HTMLElement;
    const army = el.querySelector(".parmy") as HTMLElement;
    const hero = player?.hero;
    name.textContent = hero
      ? `${hero.name} · L${hero.level} · A${hero.attack ?? 0} D${hero.defense ?? 0} P${hero.power ?? 0}`
      : "—";
    army.replaceChildren();
    if (!hero) continue;
    for (const s of hero.army) {
      const chip = document.createElement("span");
      chip.className = "chip";
      const img = document.createElement("img");
      img.src = `sprites/${neutralSprite(s.kind)}.png`;
      img.alt = s.kind;
      const num = document.createElement("span");
      num.textContent = `${s.count}`;
      chip.append(img, num);
      army.append(chip);
    }
  }
}

function drawHex(g: Phaser.GameObjects.Graphics, cx: number, cy: number): void {
  g.lineStyle(1, 0x2f2f2f, 0.6);
  g.strokePoints(
    hexPoints(cx, cy).map((p) => new Phaser.Math.Vector2(p.x, p.y)),
    true,
  );
}

/// Frames the camera for the current screen (M13-T3): the battle board is drawn
/// at the world origin, so a running battle parks the map camera and the map
/// gets it back afterwards. A fresh match centres on our own hero.
function camFrame(): void {
  const scene = state.scene;
  if (!scene) return;
  const cam = scene.cameras.main;
  if (state.battle) {
    if (!state.camParked) {
      state.camParked = { x: cam.scrollX, y: cam.scrollY };
      cam.setScroll(0, 0);
    }
    return;
  }
  if (state.camParked) {
    cam.setScroll(state.camParked.x, state.camParked.y);
    state.camParked = null;
  }
  cam.setBounds(-ISO_W * 10, -ISO_W * 10, worldW() + ISO_W * 20, worldH() + ISO_W * 20);
  const hero = state.view?.players.find((p) => p.id === state.view?.you)?.hero;
  if (!state.camCentred && hero) {
    centreOnTile(hero.pos.x, hero.pos.y);
    state.camCentred = true;
  }
}

/// M31-T4: the hero window — HoMM3's own screen. Portrait, level and the
/// experience bar, the four primary stats, mana and movement, the secondary
/// skills, the army in seven slots and what the hero carries. Every value comes
/// from the snapshot; the only client-side rule is the experience thresholds,
/// which mirror the core's `level_for_xp` (level L opens at 25*L*(L+1)).
function heroCardRender(): void {
  const card = document.getElementById("heroCard");
  if (!card) return;
  card.style.display = state.heroCard ? "flex" : "none";
  if (!state.heroCard) return;
  const v = state.view;
  const me = v?.players.find((p) => p.id === v?.you);
  const roster = me?.heroes?.length ? me.heroes : me?.hero ? [me.hero] : [];
  // A hero that left the roster (defeated, or the seat hired another) must not
  // keep the map's selection: the strip and the move intent read the same field.
  if (state.activeHero && !roster.some((h) => h.name === state.activeHero)) {
    state.activeHero = roster[0]?.name ?? null;
  }
  // The strip (M27-T3) picks who the card shows; a lone hero is the card.
  const hero = roster.find((h) => h.name === state.activeHero) ?? roster[0] ?? null;
  const set = (id: string, text: string): void => {
    const el = document.getElementById(id);
    if (el) el.textContent = text;
  };
  type Slot = { img?: string; text: string; title?: string };
  const slots = (host: HTMLElement, entries: Slot[]): void => {
    host.replaceChildren();
    for (const e of entries) {
      const slot = document.createElement("div");
      slot.className = e.img ? "slot" : "slot empty";
      if (e.title) slot.title = e.title;
      if (e.img) {
        const img = document.createElement("img");
        img.src = e.img;
        img.alt = e.text;
        slot.append(img);
      }
      const label = document.createElement("span");
      label.textContent = e.text;
      slot.append(label);
      host.append(slot);
    }
  };
  const armyHost = document.getElementById("hcArmy");
  const itemHost = document.getElementById("hcItems");
  const skillHost = document.getElementById("hcSkills");
  const bar = document.getElementById("hcXp");
  if (!armyHost || !itemHost || !skillHost || !bar) return;
  if (!hero) {
    set("hcName", "no hero");
    set("hcLevel", "");
    set("hcXpText", "");
    set("hcStats", "");
    set("hcPool", "");
    bar.style.width = "0%";
    skillHost.replaceChildren();
    armyHost.replaceChildren();
    itemHost.replaceChildren();
    return;
  }
  const level = hero.level ?? 1;
  const xp = hero.xp ?? 0;
  set("hcName", hero.name);
  set("hcLevel", `Level ${level}`);
  const floor = 25 * (level - 1) * level;
  // Level 30 is the core's cap (`level_for_xp` stops there), so there is no next.
  const next = level >= 30 ? 0 : 25 * level * (level + 1);
  const span = next - floor;
  const pct = next > floor ? Math.max(0, Math.min(100, Math.round(((xp - floor) * 100) / span))) : 100;
  bar.style.width = `${pct}%`;
  set("hcXpText", next ? `${xp} / ${next} experience` : `${xp} experience · max level`);
  set(
    "hcStats",
    `ATK ${hero.attack ?? 0} · DEF ${hero.defense ?? 0} · POW ${hero.power ?? 0} · KNW ${hero.knowledge ?? 0}`,
  );
  set(
    "hcPool",
    `Mana ${hero.mana ?? 0}/${hero.mana_max ?? 0} · Movement ${hero.movement_points} · at (${hero.pos.x},${hero.pos.y})`,
  );
  skillHost.replaceChildren();
  const skills = hero.skills ?? [];
  if (skills.length) {
    for (const s of skills) {
      const chip = document.createElement("span");
      chip.className = "slot";
      chip.title = s.kind;
      chip.textContent = `${SKILL_LABEL[s.kind] ?? s.kind} ${pips(s.rank)}`;
      skillHost.append(chip);
    }
  } else {
    const none = document.createElement("span");
    none.className = "hcSmall";
    none.textContent = "none learned";
    skillHost.append(none);
  }
  const armyCells: Slot[] = hero.army.map((s) => ({
    img: `sprites/${neutralSprite(s.kind)}.png`,
    text: `${s.count}`,
    title: s.kind,
  }));
  while (armyCells.length < 7) armyCells.push({ text: "" });
  slots(armyHost, armyCells);
  const items: Slot[] = [
    ...(hero.artifacts ?? []).map((kind) => {
      const look = artifactLook(kind);
      // Same placeholder crate the top bar uses until artefact art exists.
      return { img: "sprites/pile_cells.png", text: look.short, title: look.name };
    }),
    ...(hero.machines ?? []).map((kind) => ({ text: `⚙ ${kind.slice(0, 4)}`, title: kind })),
  ];
  slots(itemHost, items.length ? items : [{ text: "nothing carried" }]);
}

function render(): void {
  if (state.battle) drawBattle();
  else drawMap();
  camFrame();
  if (!state.battle && state.inTown && state.townScene) twRender(state.townScene);
  for (const id of ["shootBtn", "waitBtn", "defendBtn", "autoBtn", "retreatBtn"]) {
    (document.getElementById(id) as HTMLElement).style.display = state.battle ? "" : "none";
  }
  // M32-T1: the door only exists for a side that brought a hero (the snapshot
  // says so), so a garrison's or a neutral's battle never offers it.
  const retreat = document.getElementById("retreatBtn") as HTMLButtonElement | null;
  if (retreat) retreat.disabled = !state.battle?.retreatable || state.battle.winner !== null;
  // M19-T1: the spell bar is a container now, and it owns its own buttons.
  const bar = document.getElementById("spellBar") as HTMLElement | null;
  if (bar) bar.style.display = state.battle ? "contents" : "none";
  // The minimap belongs to the adventure screen only: a battle owns the frame.
  const mini = document.getElementById("minimap") as HTMLElement | null;
  if (mini) mini.style.display = state.battle ? "none" : "";
  document.getElementById("endBtn")!.style.display = state.battle ? "none" : "";
  document.getElementById("turninfo")!.textContent = hud();
  hudTopRender();
  battlePanelsRender();
  spellButtonsRender();
  adventureHudRender();
  heroCardRender();
  renderChest();
  renderGoal();
  (window as unknown as { RL: unknown }).RL = {
    view: state.view,
    battle: state.battle,
    scene: state.scene,
    // The client's own flags (inTown, heroCard, hero selection) — the snapshot
    // copies above cannot show them, and the e2e probes them.
    state,
    // Live handles survive reconnects (a rendered snapshot is not required).
    get ws() {
      return state.ws;
    },
  };
}

type WireMsg = {
  type: string;
  view?: View;
  battle?: BattleView | null;
  events?: Record<string, unknown>[];
  match_id?: string;
  reason?: string;
};

function onMessage(raw: MessageEvent): void {
  const msg = JSON.parse(raw.data as string) as WireMsg;
  // Payload variant tags are serde-lowercase: battlestarted arrives as a snapshot.arm.
  switch (msg.type) {
    case "pong":
      log("ws hello ok — ready");
      break;
    case "created":
      state.matchId = msg.match_id!;
      log(`match created — give this id to player 2: ${state.matchId}`);
      take(msg);
      break;
    case "joined":
      state.matchId = msg.match_id!;
      log(`joined match ${state.matchId}`);
      take(msg);
      break;
    case "snapshot": {
      const news = describe(msg.events ?? []);
      if (msg.view) {
        state.view = msg.view;
        MAP = msg.view.map_w ?? HOME_VIEW;
        MAPH = msg.view.map_h ?? HOME_VIEW;
      }
      if (msg.battle) {
        // Battle world coordinates are not map hovers; park the steering.
        state.hover = null;
        state.battle = msg.battle;
      } else state.battle = null;
      state.receivedAt = Date.now();
      render();
      if (news) log(news);
      break;
    }
    case "error":
      log(`⚠ ${msg.reason ?? "rejected"}`);
      break;
    default:
      break;
  }
}

function take(msg: WireMsg): void {
  if (msg.view) {
    state.view = msg.view;
    MAP = msg.view.map_w ?? HOME_VIEW;
    MAPH = msg.view.map_h ?? HOME_VIEW;
    state.camCentred = false; // a fresh seat: land the camera on our hero
  }
  state.receivedAt = Date.now();
  render();
}

function startMatch(create: boolean): void {
  if (state.matchId) return log("already in a match");
  if (!state.ws || state.ws.readyState !== WebSocket.OPEN) return log("ws not open");
  ambientOn();
  if (create) {
    const bot = (document.getElementById("botToggle") as HTMLInputElement).checked;
    state.botMatch = bot;
    send({ type: "create", turn_seconds: 60, bot });
    if (bot) log("match opened vs bot — player 2 is the AI");
  } else {
    const id = (document.getElementById("matchId") as HTMLInputElement).value.trim();
    if (!id) return log("type a match id to join");
    send({ type: "join", match_id: id });
  }
}

function connect(): void {
  const ws = new WebSocket(WS_URL);
  state.ws = ws;
  const status = document.getElementById("turninfo")!;
  ws.onopen = () => send({ type: "ping" });
  ws.onmessage = onMessage;
  ws.onerror = () => { status.textContent = "ws: error"; };
  ws.onclose = () => {
    status.textContent = "ws: closed — retrying in 1s";
    setTimeout(connect, 1000);
  };
}

document.getElementById("createBtn")!.onclick = () => startMatch(true);
// M28-T3: the end screen's button starts a fresh match.
document.getElementById("winNew")!.onclick = () => startMatch(true);
document.getElementById("joinBtn")!.onclick = () => startMatch(false);
// M13-T3: a minimap click looks there (the camera clamps to the map itself).
document.getElementById("minimap")!.addEventListener("click", (e: MouseEvent) => {
  const el = e.currentTarget as HTMLCanvasElement;
  const r = el.getBoundingClientRect();
  const x = Math.floor(((e.clientX - r.left) / r.width) * MAP);
  const y = Math.floor(((e.clientY - r.top) / r.height) * MAPH);
  if (x < 0 || y < 0 || x >= MAP || y >= MAPH) return;
  state.camCentred = true; // the player picked the spot; stop auto-centring
  centreOnTile(x, y);
  drawMinimap();
});
document.getElementById("endBtn")!.onclick = () => send({ type: "endturn" });
document.getElementById("hireBtn")!.onclick = () => send({ type: "hirehero" });
document.getElementById("shootBtn")!.onclick = () => {
  state.shootMode = !state.shootMode;
  log(`shoot mode ${state.shootMode ? "on" : "off"}`);
  document.getElementById("turninfo")!.textContent = hud();
};
// M31-T4: the top-bar chip is the hero window's other door — it stays in reach
// over the town screen too, which is where a player looks at a hero.
document.getElementById("heroChip")!.onclick = () => {
  state.heroCard = !state.heroCard;
  render();
};
document.getElementById("waitBtn")!.onclick = () => send({ type: "battlewait" });
document.getElementById("defendBtn")!.onclick = () => send({ type: "battledefend" });
// M19-T1: the spell bar's buttons arm themselves in `spellButtonsRender`.
document.getElementById("autoBtn")!.onclick = () => send({ type: "battleauto" });
// M32-T1: leaving forfeits the fight — the server decides where the hero lands.
document.getElementById("retreatBtn")!.onclick = () => send({ type: "retreat" });
setInterval(() => {
  if (state.view || state.battle) document.getElementById("turninfo")!.textContent = hud();
  if (state.inTown && state.townScene) twRender(state.townScene);
}, 500);

registerAudioBtn();
connect();
new Phaser.Game({
  type: Phaser.AUTO,
  parent: "game",
  width: B_COLS * TILE + TILE,
  height: HOME_VIEW * TILE,
  backgroundColor: "#111111",
  scene: [GameScene, TownScene] as unknown as Phaser.Scene[],
});
