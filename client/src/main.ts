import Phaser from "phaser";

// Server URL overridable via VITE_WS_URL for local runs on busy machines; default is the standard port
const WS_URL = (import.meta.env.VITE_WS_URL as string | undefined) ?? "ws://localhost:3000/ws";

const TILE = 36;
const MAP = 16;
const COL = { grid: 0x232323, p1: 0xf5b942, p2: 0x6ec7f5, pile: 0x6ee7a8, stack: 0xf87171 };

type Pos = { x: number; y: number };

type View = {
  match_id: string;
  you: number;
  day: number;
  current_player: number;
  turn_seconds: number;
  winner: number | null;
  players: {
    id: number;
    alive: boolean;
    scrap: number;
    cells: number;
    components: number;
    hero: { name: string; pos: Pos; movement_points: number; army_count: number } | null;
  }[];
  piles: { pos: Pos; resource: string; amount: number }[];
  neutrals: { pos: Pos; count: number }[];
};

const state = {
  ws: null as WebSocket | null,
  view: null as View | null,
  matchId: "",
  scene: null as Phaser.Scene | null,
  receivedAt: 0,
};

function log(text: string): void {
  const el = document.getElementById("log")!;
  el.textContent = `${new Date().toLocaleTimeString()} · ${text}\n${el.textContent}`;
}

function send(payload: Record<string, unknown>): void {
  state.ws?.send(JSON.stringify({ protocol: 1, ...payload }));
}

function hud(): string {
  const v = state.view;
  if (!v) return "waiting for a match…";
  const turn = v.current_player === v.you ? "YOUR TURN" : `p${v.current_player}'s turn`;
  const left = Math.floor(Math.max(0, state.receivedAt + v.turn_seconds * 1000 - Date.now()) / 1000);
  const me = v.players.find((p) => p.id === v.you) ?? null;
  const stock = me ? ` · scrap ${me.scrap} · cells ${me.cells} · components ${me.components}` : "";
  const winner = v.winner ? ` · GAME OVER — p${v.winner} wins` : "";
  return `day ${v.day} · ${turn} (${left}s)${stock}${winner}`;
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
      case "gameOver":
        out.push(`p${Number(e.winner)} wins!`);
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

class MapScene extends Phaser.Scene {
  constructor() {
    super("map");
  }

  create(): void {
    state.scene = this;
    this.input.on("pointerdown", (pointer: Phaser.Input.Pointer) => {
      const v = state.view;
      if (!v || v.winner !== null || v.current_player !== v.you) return;
      const x = Math.floor(pointer.worldX / TILE);
      const y = Math.floor(pointer.worldY / TILE);
      if (x >= 0 && y >= 0 && x < MAP && y < MAP) send({ type: "move", dest: { x, y } });
    });
    render();
  }
}

function drawMap(): void {
  const scene = state.scene;
  const v = state.view;
  if (!scene || !v) return;
  scene.children.removeAll();
  const g = scene.add.graphics();
  g.fillStyle(COL.grid, 1);
  for (let y = 0; y < MAP; y++) {
    for (let x = 0; x < MAP; x++) g.fillRect(x * TILE + 1, y * TILE + 1, TILE - 2, TILE - 2);
  }
  for (const pile of v.piles) {
    const cx = pile.pos.x * TILE + TILE / 2;
    const cy = pile.pos.y * TILE + TILE / 2;
    g.fillStyle(COL.pile, 1);
    g.fillTriangle(cx, cy - 9, cx - 9, cy + 9, cx + 9, cy + 9);
    scene.add.text(cx + 10, cy - 6, `${pile.amount}`, { color: "#6ee7a8", fontSize: "9px" });
  }
  for (const stack of v.neutrals) {
    const cx = stack.pos.x * TILE + TILE / 2;
    const cy = stack.pos.y * TILE + TILE / 2;
    g.fillStyle(COL.stack, 1);
    g.fillCircle(cx, cy, 10);
    scene.add.text(cx + 11, cy - 6, `${stack.count}`, { color: "#f87171", fontSize: "9px" });
  }
  for (const p of v.players) {
    if (!p.hero) continue;
    const cx = p.hero.pos.x * TILE + TILE / 2;
    const cy = p.hero.pos.y * TILE + TILE / 2;
    g.fillStyle(p.id === 1 ? COL.p1 : COL.p2, 1);
    g.fillCircle(cx, cy, 13);
    g.lineStyle(2, v.current_player === p.id ? 0xffffff : 0x555555, 1);
    g.strokeCircle(cx, cy, 13);
    scene.add.text(cx - 10, cy - 6, `${p.hero.army_count}`, { color: "#111", fontSize: "10px" });
  }
}

function render(): void {
  drawMap();
  document.getElementById("turninfo")!.textContent = hud();
  (window as unknown as { RL: unknown }).RL = { view: state.view };
}

type WireMsg = { type: string; view?: View; events?: Record<string, unknown>[]; match_id?: string; reason?: string };

function onMessage(raw: MessageEvent): void {
  const msg = JSON.parse(raw.data as string) as WireMsg;
  switch (msg.type) {
    case "pong":
      log("ws hello ok — ready");
      break;
    case "created":
      state.matchId = msg.match_id!;
      log(`match created — give this id to player 2: ${state.matchId}`);
      takeSnapshot(msg);
      break;
    case "joined":
      state.matchId = msg.match_id!;
      log(`joined match ${state.matchId}`);
      takeSnapshot(msg);
      break;
    case "snapshot": {
      const news = describe(msg.events ?? []);
      takeSnapshot(msg);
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

function takeSnapshot(msg: WireMsg): void {
  if (msg.view) {
    state.view = msg.view;
    state.receivedAt = Date.now();
    render();
  }
}

function startMatch(create: boolean): void {
  if (state.matchId) return log("already in a match");
  if (!state.ws || state.ws.readyState !== WebSocket.OPEN) return log("ws not open");
  if (create) {
    send({ type: "create", turn_seconds: 60 });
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
setInterval(() => {
  if (state.view) document.getElementById("turninfo")!.textContent = hud();
}, 500);

connect();
new Phaser.Game({
  type: Phaser.AUTO,
  parent: "game",
  width: MAP * TILE,
  height: MAP * TILE + 20,
  backgroundColor: "#111111",
  scene: MapScene as unknown as typeof Phaser.Scene,
});
