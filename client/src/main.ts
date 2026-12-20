import Phaser from "phaser";

// Server URL overridable via VITE_WS_URL for local runs on busy machines; default is the standard port
const WS_URL = (import.meta.env.VITE_WS_URL as string | undefined) ?? "ws://localhost:3000/ws";

const TILE = 36;
const MAP = 16;
const ROWH = 28;
const B_COLS = 15;
const B_ROWS = 11;
const COL = { grid: 0x232323, p1: 0xf5b942, p2: 0x6ec7f5, pile: 0x6ee7a8, stack: 0xf87171 };

type Pos = { x: number; y: number };
type Hex = { col: number; row: number };

type View = {
  match_id: string;
  you: number;
  day: number;
  current_player: number;
  turn_seconds: number;
  winner: number | null;
  terrain?: string;
  players: {
    id: number;
    alive: boolean;
    scrap: number;
    cells: number;
    components: number;
    hero: {
      name: string;
      pos: Pos;
      movement_points: number;
      level?: number;
      army: { kind: string; count: number }[];
    } | null;
  }[];
  piles: { pos: Pos; resource: string; amount: number }[];
  neutrals: { pos: Pos; count: number }[];
  towns: {
    owner: number;
    pos: Pos;
    buildings: string[];
    garrison: { kind: string; count: number }[];
  }[];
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
  }[];
};

const state = {
  ws: null as WebSocket | null,
  view: null as View | null,
  battle: null as BattleView | null,
  matchId: "",
  scene: null as Phaser.Scene | null,
  shootMode: false,
  townClosed: true,
  receivedAt: 0,
  botMatch: false,
};

function log(text: string): void {
  const el = document.getElementById("log")!;
  el.textContent = `${new Date().toLocaleTimeString()} · ${text}\n${el.textContent}`;
}

function send(payload: Record<string, unknown>): void {
  state.ws?.send(JSON.stringify({ protocol: 1, ...payload }));
}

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
  const mode = state.shootMode ? " · shoot mode" : " · click enemy=strike, empty hex=move";
  return `⚔ round ${b.round} · acting ${acting}${mine}${mode}`;
}

function describe(events: Record<string, unknown>[]): string {
  const out: string[] = [];
  for (const e of events) {
    switch (e.type) {
      case "combatResolved":
        out.push(`⚔ combat: ${e.attacker_won ? "hero wins" : "hero lost"}`);
        break;
      case "pickedUp":
        out.push(`+${e.amount as number} ${String(e.resource)}`);
        break;
      case "playerEliminated":
        out.push(`p${Number(e.player)} eliminated`);
        break;
      case "heroLevelUp":
        out.push(`${String(e.hero)} reached level ${Number(e.level)}`);
        break;
      case "gameOver":
        out.push(`p${Number(e.winner)} wins!`);
        break;
      case "encounterPending":
        out.push("⚔ battle starts");
        break;
      case "movementReset":
        out.push("new day");
        break;
      default:
        break;
    }
  }
  return out.join(" · ");
}

// ---- town panel (M3) ----
const TOWN_BUILDINGS = {
  town_hall: { label: "Town Hall (300 cells/day)", cost: "500 scrap + 300 cells", need: [] },
  capital: { label: "Capital (500 cells/day)", cost: "1000 scrap + 800 cells + 300 comp", need: ["town_hall"] },
  barracks: { label: "Barracks (raiders 30 cells/u)", cost: "400 scrap + 200 cells", need: [] },
  archery_range: { label: "Archery Range (archers 60 cells/u)", cost: "600 scrap + 300 cells + 100 comp", need: ["barracks"] },
};

function myTown(): View["towns"][number] | null {
  const v = state.view;
  if (!v) return null;
  return v.towns.find((t) => t.owner === v.you) ?? null;
}

function townPanelRender(): void {
  const panel = document.getElementById("townPanel")!;
  const town = myTown();
  const meP = state.view?.players.find((p) => p.id === state.view!.you) ?? null;
  const inTown =
    !!meP?.hero && !!town && meP.hero.pos.x === town.pos.x && meP.hero.pos.y === town.pos.y;
  if (!town || state.townClosed || !inTown) {
    panel.style.display = "none";
    return;
  }
  panel.style.display = "";
  const b = (document.getElementById("townBldg")!).textContent = town.buildings.join(", ");
  void b;
  const g = town.garrison.map((s) => `${s.count} ${s.kind}`).join("; ") || "empty";
  document.getElementById("townGar")!.textContent = `Garrison: ${g}`;
  document.getElementById("townTitle")!.textContent = `Town @ (${town.pos.x},${town.pos.y})`;
  const me = state.view?.players.find((p) => p.id === state.view!.you);
  for (const name of ["town_hall", "capital", "barracks", "archery_range"]) {
    const btn = document.getElementById(`build_${name}`) as HTMLButtonElement;
    const built = town.buildings.includes(name);
    const spec = TOWN_BUILDINGS[name as keyof typeof TOWN_BUILDINGS];
    const missing = spec.need.some((n) => !town.buildings.includes(n));
    btn.disabled = built || missing || !me || !canAfford(me, spec.cost);
  }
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
  "terrain_rough",
  "terrain_blocked",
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
] as const;
type SpriteKey = (typeof SPRITE_KEYS)[number];

function sprite(
  scene: Phaser.Scene,
  key: SpriteKey,
  cx: number,
  cy: number,
  fallbackColor: number,
  bg: Phaser.GameObjects.Graphics,
  size = 26,
  tint = 0xffffff,
): void {
  if (scene.textures.exists(key)) {
    scene.add.image(cx, cy, key).setDisplaySize(size, size).setOrigin(0.5, 0.5).setTint(tint);
  } else {
    bg.fillStyle(fallbackColor, 1);
    bg.fillRect(cx - size / 2, cy - size / 2, size, size);
  }
}

// ---- map + battle scenes ----
function hexCenter(col: number, row: number): { x: number; y: number } {
  return { x: col * TILE + (row % 2) * (TILE / 2) + TILE / 2, y: row * ROWH + ROWH - 10 };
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
  for (let row = 0; row < B_ROWS; row++) {
    for (let col = 0; col < B_COLS; col++) {
      const c = hexCenter(col, row);
      if (Math.abs(worldX - c.x) <= 17 && Math.abs(worldY - c.y) <= 14) return { col, row };
    }
  }
  return null;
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

  create(): void {
    state.scene = this;
    this.kickSpriteLoad();
    this.input.on("pointerdown", (pointer: Phaser.Input.Pointer) => {
      const b = state.battle;
      if (!b) {
        const v = state.view;
        if (!v || v.winner !== null || v.current_player !== v.you) return;
        const x = Math.floor(pointer.worldX / TILE);
        const y = Math.floor(pointer.worldY / TILE);
        if (x >= 0 && y >= 0 && x < MAP && y < MAP) {
          const town = v.towns.find((t) => t.pos.x === x && t.pos.y === y);
          const me = v.players.find((p) => p.id === v.you);
          if (town && town.owner === v.you && me?.hero && me.hero.pos.x === x && me.hero.pos.y === y) {
            // Enter the town screen only when the hero is standing in town.
            state.townClosed = false;
            townPanelRender();
            return;
          }
          send({ type: "move", dest: { x, y } });
        }
        return;
      }
      battleClick(b, pointer.worldX, pointer.worldY);
    });
    render();
  }
}

function battleClick(b: BattleView, wx: number, wy: number): void {
  if (b.winner !== null || b.acting_side !== b.your_side) return;
  const hex = hexAt(wx, wy);
  const actor = actingStack(b);
  if (!hex || !actor) return;
  if (hex.col === actor.pos.col && hex.row === actor.pos.row) return; // own hex: no-op
  const target = b.stacks.find((s) => s.pos.col === hex.col && s.pos.row === hex.row && s.side !== actor.side && s.count > 0);
  if (target) {
    const dist = hexDistance(actor.pos, { col: hex.col, row: hex.row });
    if (dist === 1) send({ type: "battlestrike", target: { col: hex.col, row: hex.row } });
    else if (actor.ranged && state.shootMode) send({ type: "battleshoot", target: { col: hex.col, row: hex.row } });
    else log("too far to strike — walk closer first (or use shoot mode)");
    return;
  }
  send({ type: "battlemove", dest: { col: hex.col, row: hex.row } });
}

function drawMap(): void {
  const scene = state.scene;
  const v = state.view;
  if (!scene || !v) return;
  scene.children.removeAll();
  // bg (depth 0) carries the fills and sprite-fallback shapes; line (depth 5)
  // carries the overlays so sprites never hide rings or health strips.
  const bg = scene.add.graphics();
  const line = scene.add.graphics();
  line.setDepth(5);
  // Terrain: '.' clear, '=' rough, 'x' blocked (row-major x-then-y, index x*MAP+y).
  const terrain = v.terrain ?? "";
  for (let x = 0; x < MAP; x++) {
    for (let y = 0; y < MAP; y++) {
      const mark = terrain[x * MAP + y] ?? ".";
      const key: SpriteKey | null =
        mark === "x" ? "terrain_blocked" : mark === "=" ? "terrain_rough" : "terrain_clear";
      const cx = x * TILE + TILE / 2;
      const cy = y * TILE + TILE / 2;
      if (key)
        sprite(
          scene,
          key,
          cx,
          cy,
          mark === "x" ? 0x0c0c0c : mark === "=" ? 0x3f3323 : COL.grid,
          bg,
          TILE,
        );
      else bg.fillRect(x * TILE + 1, y * TILE + 1, TILE - 2, TILE - 2);
    }
  }
  for (const pile of v.piles) {
    const cx = pile.pos.x * TILE + TILE / 2;
    const cy = pile.pos.y * TILE + TILE / 2;
    const key: SpriteKey = pile.resource === "scrap" ? "pile_scrap" : pile.resource === "cells" ? "pile_cells" : "pile_components";
    sprite(scene, key, cx, cy, COL.pile, bg, 20);
    scene.add
      .text(cx + 10, cy - 6, `${pile.amount}`, { color: "#6ee7a8", fontSize: "9px" })
      .setDepth(6);
  }
  for (const stack of v.neutrals) {
    const cx = stack.pos.x * TILE + TILE / 2;
    const cy = stack.pos.y * TILE + TILE / 2;
    sprite(scene, "unit_raiders", cx, cy, COL.stack, bg, 22);
    scene.add
      .text(cx + 11, cy - 6, `${stack.count}`, { color: "#f87171", fontSize: "9px" })
      .setDepth(6);
  }
  for (const t of v.towns) {
    const tx = t.pos.x * TILE + 3;
    const ty = t.pos.y * TILE + 3;
    // The town tile mirrors the strongest built hall (village_hall is the
    // seeded default, so an empty buildings list still has a sprite), tinted
    // by owner; smaller built facilities show as corner badges.
    const key: SpriteKey = t.buildings.includes("capital")
      ? "town_capital"
      : t.buildings.includes("town_hall")
      ? "town_town_hall"
      : "town_village_hall";
    sprite(scene, key, tx + TILE / 2 - 3, ty + TILE / 2 - 3, 0x8a6a2b, bg, TILE - 4, t.owner === 1 ? 0xffe2a8 : 0xaad8ff);
    if (t.buildings.includes("barracks")) {
      sprite(scene, "town_barracks", tx + TILE - 9, ty + TILE - 9, 0x8a6a2b, bg, 14, 0xffffff);
    }
    if (t.buildings.includes("archery_range")) {
      sprite(scene, "town_archery_range", tx + TILE - 23, ty + TILE - 9, 0x8a6a2b, bg, 14, 0xffffff);
    }
    line.lineStyle(2, v.current_player === t.owner ? 0xffffff : 0x333333, 1);
    line.strokeRect(tx, ty, TILE - 6, TILE - 6);
    scene.add
      .text(tx + 3, ty + 1, `${t.garrison.reduce((n, s) => n + s.count, 0)}`, { color: "#eee", fontSize: "10px" })
      .setDepth(6);
  }
  for (const p of v.players) {
    if (!p.hero) continue;
    const cx = p.hero.pos.x * TILE + TILE / 2;
    const cy = p.hero.pos.y * TILE + TILE / 2;
    sprite(scene, "unit_riflemen", cx, cy, p.id === 1 ? COL.p1 : COL.p2, bg, 24, p.id === 1 ? 0xffd27a : 0x9dd3ff);
    line.lineStyle(2, v.current_player === p.id ? 0xffffff : 0x555555, 1);
    line.strokeCircle(cx, cy, 13);
    const total = p.hero.army.reduce((n, s) => n + s.count, 0);
    scene.add
      .text(cx - 10, cy - 6, `${total}`, { color: "#111", fontSize: "10px" })
      .setDepth(6);
  }
}

function drawBattle(): void {
  const scene = state.scene;
  const b = state.battle;
  if (!scene || !b) return;
  scene.children.removeAll();
  const bg = scene.add.graphics();
  const line = scene.add.graphics();
  line.setDepth(5);
  bg.fillStyle(0x181818, 1);
  bg.fillRect(0, 0, B_COLS * TILE + TILE, B_ROWS * ROWH + 30);
  for (let row = 0; row < B_ROWS; row++) {
    for (let col = 0; col < B_COLS; col++) {
      const c = hexCenter(col, row);
      drawHex(bg, c.x, c.y);
    }
  }
  for (const s of b.stacks) {
    const c = hexCenter(s.pos.col, s.pos.row);
    const mine = s.side === b.your_side;
    const color = mine ? COL.p1 : COL.p2;
    if (s.kind === b.acting) {
      line.lineStyle(3, 0xffffff, 1);
      line.strokeCircle(c.x, c.y, 17);
    }
    const key: SpriteKey | null =
      s.kind === "raiders"
        ? "unit_raiders"
        : s.kind === "archers"
        ? "unit_archers"
        : s.kind === "riflemen"
        ? "unit_riflemen"
        : s.kind === "wolves"
        ? "unit_wolves"
        : null;
    if (key) sprite(scene, key, c.x, c.y, color, bg, 22, mine ? 0xffd27a : 0x9dd3ff);
    else {
      bg.fillStyle(color, 1);
      bg.fillCircle(c.x, c.y, 13);
    }
    line.lineStyle(2, s.defending ? 0x8ac5ff : mine ? 0xffd27a : 0x111111, 1);
    line.strokeCircle(c.x, c.y, 13);
    scene.add
      .text(c.x - (s.count > 9 ? 8 : 4), c.y - 6, `${s.count}`, { color: "#111", fontSize: "10px" })
      .setDepth(6);
    if (s.ranged) scene.add.text(c.x - 2, c.y - 16, "→", { color: "#eee", fontSize: "8px" }).setDepth(6);
    // Hit-point strip through the lower circle half: 16px wide, 3px tall,
    // scaled by the stack's OWN deployment pool, one pixel min while alive
    // (per the #36 review: recomputing by the battle's biggest stack always
    // filled the healthiest bar, and a bar below the circle crossed the
    // neighboring hex).
    if ((s.hp ?? 0) > 0) {
      const scale = (s.hp_max && s.hp_max > 0 ? s.hp_max : s.hp) ?? 1;
      const w = Math.min(16, Math.max(1, Math.round((16 * (s.hp ?? 0)) / scale)));
      bg.fillStyle(0x111111, 1);
      bg.fillRect(c.x - 8, c.y + 5, 16, 3);
      bg.fillStyle(0x6ee7a8, 1);
      bg.fillRect(c.x - 8, c.y + 5, w, 3);
    }
  }
}

function drawHex(g: Phaser.GameObjects.Graphics, cx: number, cy: number): void {
  const pts: { x: number; y: number }[] = [];
  for (let i = 0; i < 6; i++) {
    const a = (Math.PI / 180) * (60 * i);
    pts.push({ x: cx + 18 * Math.cos(a), y: cy + 18 * Math.sin(a) });
  }
  g.lineStyle(1, 0x2f2f2f, 1);
  g.strokePoints(
    pts.map((p) => new Phaser.Math.Vector2(p.x, p.y)),
    true,
  );
}

function render(): void {
  if (state.battle) drawBattle();
  else drawMap();
  for (const id of ["shootBtn", "waitBtn", "defendBtn", "autoBtn"]) {
    (document.getElementById(id) as HTMLElement).style.display = state.battle ? "" : "none";
  }
  if (!state.battle) townPanelRender();
  document.getElementById("endBtn")!.style.display = state.battle ? "none" : "";
  document.getElementById("turninfo")!.textContent = hud();
  (window as unknown as { RL: unknown }).RL = {
    view: state.view,
    battle: state.battle,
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
      if (msg.view) state.view = msg.view;
      if (msg.battle) state.battle = msg.battle;
      else state.battle = null;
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
  if (msg.view) state.view = msg.view;
  state.receivedAt = Date.now();
  render();
}

function startMatch(create: boolean): void {
  if (state.matchId) return log("already in a match");
  if (!state.ws || state.ws.readyState !== WebSocket.OPEN) return log("ws not open");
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
document.getElementById("joinBtn")!.onclick = () => startMatch(false);
document.getElementById("endBtn")!.onclick = () => send({ type: "endturn" });
document.getElementById("shootBtn")!.onclick = () => {
  state.shootMode = !state.shootMode;
  log(`shoot mode ${state.shootMode ? "on" : "off"}`);
  document.getElementById("turninfo")!.textContent = hud();
};
document.getElementById("waitBtn")!.onclick = () => send({ type: "battlewait" });
document.getElementById("defendBtn")!.onclick = () => send({ type: "battledefend" });
document.getElementById("autoBtn")!.onclick = () => send({ type: "battleauto" });
for (const name of ["town_hall", "capital", "barracks", "archery_range"]) {
  (document.getElementById(`build_${name}`) as HTMLButtonElement).onclick = () =>
    send({ type: "build", building: name });
}
document.getElementById("recRaiderBtn")!.onclick = () => send({ type: "recruit", unit: "raiders", count: 2 });
document.getElementById("recArcherBtn")!.onclick = () => send({ type: "recruit", unit: "archers", count: 2 });
document.getElementById("closeTownBtn")!.onclick = () => {
  state.townClosed = true;
  document.getElementById("townPanel")!.style.display = "none";
};
setInterval(() => {
  if (state.view || state.battle) document.getElementById("turninfo")!.textContent = hud();
}, 500);

connect();
new Phaser.Game({
  type: Phaser.AUTO,
  parent: "game",
  width: B_COLS * TILE + TILE,
  height: MAP * TILE,
  backgroundColor: "#111111",
  scene: GameScene as unknown as typeof Phaser.Scene,
});
