export interface Size {
  width: number;
  height: number;
}

// Same shape as glyph_render::CanvasCmd, serialized as tagged objects.
export type CanvasCmd =
  | { op: "save" }
  | { op: "restore" }
  | { op: "transform"; m: [number, number, number, number, number, number] }
  | { op: "beginPath" }
  | { op: "moveTo"; x: number; y: number }
  | { op: "lineTo"; x: number; y: number }
  | { op: "closePath" }
  | { op: "fill" }
  | { op: "stroke" }
  | { op: "fillText"; text: string; x: number; y: number };

export class GlyphCanvas {
  constructor(private canvas: HTMLCanvasElement) {}

  clear() {
    const ctx = this.canvas.getContext("2d");
    if (ctx) ctx.clearRect(0, 0, this.canvas.width, this.canvas.height);
  }

  // Replays a command list produced by the canvas backend.
  render(cmds: CanvasCmd[]) {
    const ctx = this.canvas.getContext("2d");
    if (!ctx) return;
    for (const c of cmds) {
      switch (c.op) {
        case "save": ctx.save(); break;
        case "restore": ctx.restore(); break;
        case "transform": ctx.transform(...c.m); break;
        case "beginPath": ctx.beginPath(); break;
        case "moveTo": ctx.moveTo(c.x, c.y); break;
        case "lineTo": ctx.lineTo(c.x, c.y); break;
        case "closePath": ctx.closePath(); break;
        case "fill": ctx.fill(); break;
        case "stroke": ctx.stroke(); break;
        case "fillText": ctx.fillText(c.text, c.x, c.y); break;
      }
    }
  }
}

export default { GlyphCanvas };
