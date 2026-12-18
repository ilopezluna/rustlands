import Phaser from "phaser";

// Server URL overridable via VITE_WS_URL for local runs on busy machines; default is the standard port
const WS_URL = (import.meta.env.VITE_WS_URL as string | undefined) ?? "ws://localhost:3000/ws";

function startHello(): void {
  const status = document.getElementById("ws-status");
  const ws = new WebSocket(WS_URL);
  ws.onopen = () => ws.send(JSON.stringify({ protocol: 1, type: "ping" }));
  ws.onmessage = (ev) => {
    const msg = JSON.parse(ev.data as string) as { protocol: number; type: string };
    status!.textContent = msg.type === "pong" && msg.protocol === 1 ? "ws: hello ok" : `ws: unexpected ${ev.data}`;
  };
  ws.onerror = () => { status!.textContent = "ws: error"; };
  ws.onclose = () => { status!.textContent = "ws: closed"; };
}

class Boot extends Phaser.Scene {
  constructor() {
    super("boot");
  }
  create(): void {
    this.add.text(10, 10, "rustlands boot ok", { color: "#c8c8c8" });
  }
}

startHello();
new Phaser.Game({
  type: Phaser.AUTO,
  parent: "game",
  width: 800,
  height: 600,
  backgroundColor: "#111111",
  scene: Boot,
});
