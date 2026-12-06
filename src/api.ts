import { invoke } from '@tauri-apps/api/core';
export type Entry = { id: string; created_at: number; width: number; height: number; text: string };
export type Status = { engine: string; models: string | null; warnings: string[]; data_directory: string };
export const api = {
  capture: (index: number) => invoke<string>('capture', { index }),
  monitors: () => invoke<{ index: number; name: string }[]>('monitors'),
  recognize: (png: string) => invoke<string>('recognize', { png }),
  save: (png: string, text: string) => invoke<Entry>('save_capture', { png, text }),
  search: (query: string) => invoke<Entry[]>('search_history', { query }),
  load: (id: string) => invoke<string>('load_history', { id }),
  delete: (id: string) => invoke<void>('delete_history', { id }),
  status: () => invoke<Status>('status'),
  initialCapture: () => invoke<boolean | null>('initial_capture'),
  exportPng: (png: string) => invoke<boolean>('export_png', { png }),
  selectionMode: (active: boolean, index: number) => invoke<void>('selection_mode', {active,index}),
};
