import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from 'react';
import { imagePoint, pushAction, redo, render, undo, type Action, type Timeline, type Tool } from './editor';

export type EditorHandle = { png: () => string; undo: () => void; redo: () => void };
export const Editor = forwardRef<EditorHandle, { source: string; tool: Tool; color: string; width: number; onChange: () => void }>(function Editor({ source, tool, color, width, onChange }, ref) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const base = useRef<HTMLImageElement | null>(null);
  const [timeline, setTimeline] = useState<Timeline>({ past: [], future: [] });
  const [draft, setDraft] = useState<Action | null>(null);
  const [loaded, setLoaded] = useState(false);
  const clean = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    setLoaded(false); setTimeline({ past: [], future: [] }); setDraft(null);
    const image = new Image(); let cancelled = false;
    image.onload = () => { if (!cancelled) { base.current = image; setLoaded(true); } };
    image.src = source;
    return () => { cancelled = true; };
  }, [source]);

  useEffect(() => {
    if (!loaded || !base.current || !canvasRef.current) return;
    const output = render(base.current, timeline.past); clean.current = output;
    const display = canvasRef.current; display.width = output.width; display.height = output.height;
    const ctx = display.getContext('2d')!; ctx.drawImage(output, 0, 0);
    if (draft) {
      if (draft.tool === 'crop') {
        ctx.setLineDash([8, 5]); ctx.strokeStyle = '#38bdf8'; ctx.lineWidth = 2;
        ctx.strokeRect(draft.start.x, draft.start.y, draft.end.x - draft.start.x, draft.end.y - draft.start.y);
      } else {
        // Render directly from the decoded source; avoid asynchronous previews
        // painting an old pointer position after the next frame.
        ctx.drawImage(render(base.current, [...timeline.past, draft]), 0, 0);
      }
    }
  }, [loaded, timeline, draft]);

  useImperativeHandle(ref, () => ({
    png: () => { if (!clean.current || !loaded) throw new Error('Изображение ещё загружается'); return clean.current.toDataURL('image/png'); },
    undo: () => { setTimeline(undo); onChange(); }, redo: () => { setTimeline(redo); onChange(); },
  }), [loaded, onChange]);

  return <div className="canvas-surface"><canvas ref={canvasRef} aria-label="Редактор снимка: перетащите мышь для применения инструмента"
    onPointerDown={event => {
      if (!loaded || event.button !== 0) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      const point = imagePoint(event.clientX, event.clientY, event.currentTarget.getBoundingClientRect(), event.currentTarget.width, event.currentTarget.height);
      setDraft({ tool, color, width, start: point, end: point });
    }}
    onPointerMove={event => {
      if (!draft) return;
      const end = imagePoint(event.clientX, event.clientY, event.currentTarget.getBoundingClientRect(), event.currentTarget.width, event.currentTarget.height);
      setDraft({ ...draft, end });
    }}
    onPointerUp={event => {
      if (!draft) return;
      if (Math.hypot(draft.end.x - draft.start.x, draft.end.y - draft.start.y) > 2) { setTimeline(state => pushAction(state, draft)); onChange(); }
      setDraft(null); event.currentTarget.releasePointerCapture(event.pointerId);
    }} onPointerCancel={() => setDraft(null)} />
    {!loaded && <div className="empty-state">Загрузка изображения…</div>}
  </div>;
});
