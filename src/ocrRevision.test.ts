import { expect, it } from 'vitest';
import { recognizeAtRevision } from './ocrRevision';

it('discards OCR text if the image changed before recognition completed', async () => {
  let revision = 1;
  let finish!: (text: string) => void;
  let committed = '';
  const pending = recognizeAtRevision(() => revision, () => new Promise<string>(resolve => { finish = resolve; }), text => { committed = text; });
  revision = 2;
  finish('private text from unredacted image');
  expect(await pending).toBe(false);
  expect(committed).toBe('');
});

it('accepts OCR text when the captured image revision is unchanged', async () => {
  let committed = '';
  expect(await recognizeAtRevision(() => 4, async () => 'Привет Hello', text => { committed = text; })).toBe(true);
  expect(committed).toBe('Привет Hello');
});
