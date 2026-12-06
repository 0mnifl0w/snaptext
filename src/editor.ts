export type Point = { x: number; y: number };
export type Tool = 'crop' | 'arrow' | 'rectangle' | 'highlight' | 'blur';
export type Action = { tool: Tool; start: Point; end: Point; color: string; width: number };
export type Timeline = { past: Action[]; future: Action[] };

export function imagePoint(x: number, y: number, bounds: { left: number; top: number; width: number; height: number }, width: number, height: number): Point {
  return { x: Math.max(0, Math.min(width, (x - bounds.left) * width / bounds.width)), y: Math.max(0, Math.min(height, (y - bounds.top) * height / bounds.height)) };
}
export function rectangle(a: Point, b: Point) {
  return { x: Math.min(a.x, b.x), y: Math.min(a.y, b.y), width: Math.abs(a.x - b.x), height: Math.abs(a.y - b.y) };
}
export function selectionRect(a: Point, b: Point, width: number, height: number) {
  const clamp = (point: Point) => ({x: Math.max(0,Math.min(width,point.x)), y: Math.max(0,Math.min(height,point.y))});
  const r = rectangle(clamp(a), clamp(b));
  const x = Math.floor(r.x), y = Math.floor(r.y);
  const right = Math.min(width, Math.ceil(r.x + r.width)), bottom = Math.min(height, Math.ceil(r.y + r.height));
  return r.width < 1 || r.height < 1 ? null : {x,y,width:right-x,height:bottom-y};
}
export function pushAction(state: Timeline, action: Action): Timeline { return { past: [...state.past, action], future: [] }; }
export function undo(state: Timeline): Timeline {
  return state.past.length ? { past: state.past.slice(0, -1), future: [state.past[state.past.length - 1], ...state.future] } : state;
}
export function redo(state: Timeline): Timeline {
  return state.future.length ? { past: [...state.past, state.future[0]], future: state.future.slice(1) } : state;
}

export function render(base: HTMLImageElement, actions: Action[]): HTMLCanvasElement {
  let canvas = document.createElement('canvas');
  canvas.width = base.naturalWidth; canvas.height = base.naturalHeight;
  canvas.getContext('2d')!.drawImage(base, 0, 0);
  for (const action of actions) {
    const ctx = canvas.getContext('2d')!;
    const r = rectangle(action.start, action.end);
    if (action.tool === 'crop') {
      if (r.width < 1 || r.height < 1) continue;
      const cropped = document.createElement('canvas');
      cropped.width = Math.max(1, Math.floor(r.width)); cropped.height = Math.max(1, Math.floor(r.height));
      cropped.getContext('2d')!.drawImage(canvas, r.x, r.y, r.width, r.height, 0, 0, cropped.width, cropped.height);
      canvas = cropped; continue;
    }
    ctx.save(); ctx.strokeStyle = action.color; ctx.fillStyle = action.color;
    ctx.lineWidth = action.width; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
    switch (action.tool) {
      case 'rectangle': ctx.strokeRect(r.x, r.y, r.width, r.height); break;
      case 'highlight': ctx.globalAlpha = 0.32; ctx.fillRect(r.x, r.y, r.width, r.height); break;
      case 'arrow': {
        const { start: a, end: b } = action;
        const angle = Math.atan2(b.y - a.y, b.x - a.x), head = Math.max(14, action.width * 4);
        ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
        ctx.beginPath(); ctx.moveTo(b.x, b.y);
        ctx.lineTo(b.x - head * Math.cos(angle - Math.PI / 6), b.y - head * Math.sin(angle - Math.PI / 6));
        ctx.lineTo(b.x - head * Math.cos(angle + Math.PI / 6), b.y - head * Math.sin(angle + Math.PI / 6)); ctx.closePath(); ctx.fill(); break;
      }
      case 'blur': {
        // Downsample and upscale the selected pixels. Unlike ctx.filter this
        // also works in WebKitGTK where Canvas blur support varies.
        if (r.width < 1 || r.height < 1) break;
        const reduced = document.createElement('canvas');
        reduced.width = Math.max(1, Math.ceil(r.width / 18)); reduced.height = Math.max(1, Math.ceil(r.height / 18));
        reduced.getContext('2d')!.drawImage(canvas, r.x, r.y, r.width, r.height, 0, 0, reduced.width, reduced.height);
        ctx.imageSmoothingEnabled = true; ctx.imageSmoothingQuality = 'high';
        ctx.drawImage(reduced, 0, 0, reduced.width, reduced.height, r.x, r.y, r.width, r.height); break;
      }
    }
    ctx.restore();
  }
  return canvas;
}
