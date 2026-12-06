import { describe, it, expect } from 'vitest';
import { imagePoint, rectangle, selectionRect, pushAction, undo, redo, type Timeline } from './editor';

describe('editor geometry', () => {
  it('rounds screen selection to image pixels and rejects empty drags', () => {
    expect(selectionRect({x: 100.8,y: 90.2}, {x: 20.2,y: 10.9}, 100, 80)).toEqual({x:20,y:10,width:80,height:70});
    expect(selectionRect({x:4,y:4},{x:4,y:20},100,80)).toBeNull();
  });
  it('maps CSS pixels into HiDPI image coordinates and clamps edges', () => {
    expect(imagePoint(60, 45, { left: 10, top: 20, width: 100, height: 50 }, 200, 100)).toEqual({ x: 100, y: 50 });
    expect(imagePoint(-1, 400, { left: 10, top: 20, width: 100, height: 50 }, 200, 100)).toEqual({ x: 0, y: 100 });
  });
  it('normalizes reversed drag without negative dimensions', () => {
    expect(rectangle({ x: 30, y: 40 }, { x: 10, y: 15 })).toEqual({ x: 10, y: 15, width: 20, height: 25 });
  });
});
describe('undo history', () => {
  it('restores actions and discards redo when a new action is drawn', () => {
    const a = { tool: 'rectangle' as const, start: { x: 0, y: 0 }, end: { x: 10, y: 10 }, color: '#ffffff', width: 3 };
    const initial: Timeline = { past: [], future: [] };
    const drawn = pushAction(initial, a);
    expect(undo(drawn).past).toHaveLength(0);
    expect(redo(undo(drawn)).past).toEqual([a]);
    expect(pushAction(undo(drawn), { ...a, color: '#000000' }).future).toEqual([]);
    expect(drawn.past).toEqual([a]);
  });
});
