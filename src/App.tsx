import { useCallback, useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { api, type Entry, type Status } from './api';
import { Editor, type EditorHandle } from './ScreenshotEditor';
import type { Tool } from './editor';
import { recognizeAtRevision } from './ocrRevision';
import { RegionSelection } from './RegionSelection';

const tools: { id: Tool; icon: string; label: string; key: string }[] = [
  { id: 'crop', icon: '⌗', label: 'Обрезка', key: '1' },
  { id: 'arrow', icon: '↗', label: 'Стрелка', key: '2' },
  { id: 'rectangle', icon: '□', label: 'Прямоугольник', key: '3' },
  { id: 'highlight', icon: '▰', label: 'Маркер', key: '4' },
  { id: 'blur', icon: '▦', label: 'Блюр', key: '5' },
];

export default function App() {
  const [source, setSource] = useState('');
  const [tool, setTool] = useState<Tool>('arrow');
  const [color, setColor] = useState('#38bdf8');
  const [width, setWidth] = useState(4);
  const [text, setText] = useState('');
  const [entries, setEntries] = useState<Entry[]>([]);
  const [query, setQuery] = useState('');
  const [busy, setBusy] = useState('');
  const [message, setMessage] = useState('');
  const [error, setError] = useState('');
  const [status, setStatus] = useState<Status | null>(null);
  const [settings, setSettings] = useState(false);
  const [monitors, setMonitors] = useState<{ index: number; name: string }[]>([]);
  const [monitor, setMonitor] = useState(0);
  const editor = useRef<EditorHandle>(null);
  const imported = useRef<HTMLInputElement>(null);
  const gate = useRef(false);
  const captureRef = useRef<(ocr: boolean) => void>(() => {});
  const [autoOcr, setAutoOcr] = useState(false);
  const [changed, setChanged] = useState(false);
  const revision = useRef(0);
  const [region, setRegion] = useState<{source:string;ocr:boolean} | null>(null);
  const selecting = useRef(false);

  const openImage = (image: string, extracted = '') => {
    revision.current += 1;
    setSource(image); setText(extracted); setChanged(false);
  };

  const run = useCallback(async (label: string, operation: () => Promise<void>) => {
    if (gate.current) return;
    gate.current = true; setBusy(label); setError(''); setMessage('');
    try { await operation(); } catch (failure) { setError(String(failure)); }
    finally { gate.current = false; setBusy(''); }
  }, []);

  useEffect(() => {
    let cancelled = false;
    const timer = setTimeout(() => {
      api.search(query).then(result => { if (!cancelled) setEntries(result); }).catch(failure => { if (!cancelled) setError(String(failure)); });
    }, 180);
    return () => { cancelled = true; clearTimeout(timer); };
  }, [query]);

  useEffect(() => {
    api.status().then(setStatus).catch(failure => setError(String(failure)));
    api.monitors().then(setMonitors).catch(() => setMonitors([]));
    const unlisten = listen<boolean>('capture-request', event => captureRef.current(event.payload));
    void unlisten.then(() => api.initialCapture()).then(initial => { if (initial !== null) captureRef.current(initial); }).catch(failure => setError(String(failure)));
    return () => { void unlisten.then(dispose => dispose()); };
  }, []);

  useEffect(() => {
    if (settings) api.status().then(setStatus).catch(failure => setError(String(failure)));
  }, [settings]);

  const capture = (ocr = false) => void run('Захват экрана…', async () => {
    if (selecting.current) return;
    const image = await api.capture(monitor);
    await api.selectionMode(true,monitor);
    selecting.current=true;setRegion({source:image,ocr});
  });
  captureRef.current = capture;

  const recognize = () => void run('Распознавание rus + eng…', async () => {
    if (!editor.current) return;
    const png = editor.current.png();
    await recognizeAtRevision(() => revision.current, () => api.recognize(png), result => {
      setText(result); setChanged(false);
      setMessage(result ? 'Текст распознан локально' : 'На изображении не найден текст');
    });
  });

  // OCR capture uses the exact captured pixels, before the user adds annotations.
  useEffect(() => {
    if (!autoOcr || !source) return;
    setAutoOcr(false);
    void run('Распознавание rus + eng…', async () => {
      await recognizeAtRevision(() => revision.current, () => api.recognize(source), result => { setText(result); setChanged(false); });
    });
  }, [autoOcr, source, run]);

  const save = () => void run('Сохранение…', async () => {
    if (!editor.current) return;
    // Edited images do not inherit OCR text from the unredacted image.
    await api.save(editor.current.png(), changed ? '' : text);
    setEntries(await api.search(query)); setMessage('Снимок сохранён в историю');
  });

  const exportImage = () => void run('Экспорт PNG…', async () => {
      if (!editor.current) return;
      const saved = await api.exportPng(editor.current.png());
      setMessage(saved ? 'PNG сохранён' : 'Экспорт отменён');
  });

  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if (selecting.current) return;
      if (gate.current) { if (event.ctrlKey && ['z', 's'].includes(event.key.toLowerCase())) event.preventDefault(); return; }
      if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement) return;
      if (event.ctrlKey && event.key.toLowerCase() === 'z') { event.preventDefault(); event.shiftKey ? editor.current?.redo() : editor.current?.undo(); }
      else if (event.ctrlKey && event.key.toLowerCase() === 's' && !event.shiftKey) { event.preventDefault(); exportImage(); }
      else if (!event.ctrlKey && tools.some(item => item.key === event.key)) setTool(tools.find(item => item.key === event.key)!.id);
      else if (event.key === 'Escape') setSettings(false);
    };
    window.addEventListener('keydown', handler); return () => window.removeEventListener('keydown', handler);
  });

  const onEdit = useCallback(() => { revision.current += 1; setText(''); setChanged(true); }, []);

  const finishRegion = (png?:string) => void run('Завершение выделения…',async()=>{
    const pending=region;
    await api.selectionMode(false,monitor);
    setRegion(null);selecting.current=false;
    if(png && pending){openImage(png);setAutoOcr(pending.ocr);}
  });

  return <div className="app-shell">
    {region && <RegionSelection source={region.source} onSelect={png=>finishRegion(png)} onCancel={()=>finishRegion()} />}
    <aside className="sidebar">
      <div className="brand"><span className="brand-icon">⌗</span><div>SnapText<span className="brand-sub">CAPTURE. EXTRACT. KEEP.</span></div></div>
      <button className="capture-button" disabled={!!busy} onClick={() => capture()}><span>＋</span> Новый снимок <kbd>⌃ ⇧ S</kbd></button>
      <button className="import-button" disabled={!!busy} onClick={() => imported.current?.click()}>Открыть изображение <span>↗</span></button>
      <input ref={imported} type="file" accept="image/png,image/jpeg" className="hidden" onChange={event => {
        const file = event.target.files?.[0]; if (!file) return;
        if (file.size > 60_000_000) { setError('Файл превышает 60 МБ'); return; }
        const reader = new FileReader(); reader.onload = () => { if (!gate.current) openImage(String(reader.result)); };
        reader.onerror = () => setError('Не удалось прочитать файл'); reader.readAsDataURL(file); event.target.value = '';
      }} />
      <div className="section-title">БИБЛИОТЕКА <span>{entries.length}</span></div>
      <label className="search"><span>⌕</span><input value={query} onChange={event => setQuery(event.target.value)} placeholder="Поиск по тексту…" aria-label="Поиск истории" /></label>
      <div className="history-list">
        {entries.length === 0 && <div className="history-empty">{query ? 'Ничего не найдено' : 'Здесь появятся сохранённые снимки'}</div>}
        {entries.map(entry => <div className="history-card" key={entry.id}>
            <button className="history-open" disabled={!!busy} onClick={() => void run('Открытие…', async () => { openImage(await api.load(entry.id), entry.text); })}>
            <span className="history-icon">▧</span><span><strong>{entry.text.slice(0, 36) || 'Снимок экрана'}</strong><small>{new Date(entry.created_at).toLocaleString('ru-RU', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })} · {entry.width} × {entry.height}</small></span>
          </button>
          <button className="history-delete" aria-label="Удалить снимок" disabled={!!busy} onClick={() => void run('Удаление…', async () => { await api.delete(entry.id); setEntries(await api.search(query)); })}>×</button>
        </div>)}
      </div>
      <div className="sidebar-bottom"><span className="local-dot" /> Всё хранится на устройстве<button onClick={() => setSettings(!settings)} aria-label="Настройки">⚙</button></div>
    </aside>

    <main className="workspace">
      <header className="topbar"><div><span className="eyebrow">РАБОЧАЯ ОБЛАСТЬ</span><h1>Снимок → текст<span className="accent">.</span></h1></div><div className="offline-badge"><span className="local-dot" /> OFFLINE OCR <span>RU + EN</span></div></header>
      <div className="editor-toolbar"><div className="tool-group">{tools.map(item => <button disabled={!!busy || !source} title={`${item.label} (${item.key})`} aria-label={item.label} aria-pressed={tool === item.id} className={tool === item.id ? 'tool active' : 'tool'} key={item.id} onClick={() => setTool(item.id)}>{item.icon}</button>)}</div>
        <div className="toolbar-divider" /><input type="color" aria-label="Цвет аннотации" value={color} onChange={event => setColor(event.target.value)} /><select aria-label="Толщина линии" value={width} onChange={event => setWidth(Number(event.target.value))}><option value={2}>2 px</option><option value={4}>4 px</option><option value={8}>8 px</option><option value={14}>14 px</option></select>
        <div className="toolbar-spacer" /><button className="text-button" disabled={!!busy || !source} onClick={() => editor.current?.undo()} title="Отмена Ctrl+Z">↶</button><button className="text-button" disabled={!!busy || !source} onClick={() => editor.current?.redo()} title="Повтор Ctrl+Shift+Z">↷</button><div className="toolbar-divider" /><button className="text-button export-button" disabled={!!busy || !source} onClick={exportImage}>↓ PNG</button>
      </div>

      <div className="editor-area" aria-busy={!!busy} style={busy ? { pointerEvents: 'none' } : undefined}>
        {source ? <Editor ref={editor} source={source} tool={tool} color={color} width={width} onChange={onEdit} /> : <div className="empty-state"><div className="empty-art"><span>⌗</span><i>T</i></div><span className="eyebrow">МЕНЬШЕ ПЕРЕПЕЧАТЫВАНИЯ</span><h2>Поймайте момент.<br />Заберите текст.</h2><p>Сделайте снимок или откройте изображение.<br />Выделите нужное — SnapText прочитает остальное.</p><button className="primary" disabled={!!busy} onClick={() => capture()}>＋ Сделать первый снимок</button><div className="shortcut-hint"><kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>S</kbd></div></div>}
        {source && <div className="canvas-caption"><span>{tools.find(item => item.id === tool)?.label} · перетащите для выделения</span><span>1–5 инструменты · Ctrl+Z отмена</span></div>}
      </div>
      <div className="status-line" role="status">{busy ? <><span className="spinner" />{busy}</> : error ? <span className="error-text">{error}</span> : message || 'Готов к захвату · без облака и подписки'}</div>
      <section className="ocr-panel"><div className="ocr-header"><div><span className="text-icon">Tt</span><strong>Извлечённый текст</strong><span className="subtle">{text.length ? `${text.length} символов` : 'Русский + English'}</span></div><button className="primary" disabled={!!busy || !source} onClick={recognize}>✧ Распознать текст</button></div>
        <textarea value={text} onChange={event => setText(event.target.value)} placeholder="Здесь появится распознанный текст. Его можно отредактировать перед сохранением." aria-label="Распознанный текст" spellCheck={false} />
        <div className="ocr-footer"><span><span className="local-dot" /> Обработка на вашем устройстве</span><div><button className="text-button" disabled={!text} onClick={() => void navigator.clipboard.writeText(text).then(() => setMessage('Текст скопирован')).catch(failure => setError(String(failure)))}>Копировать текст</button><button className="secondary" disabled={!!busy || !source} onClick={save}>Сохранить в историю ↗</button></div></div>
      </section>
    </main>

    {settings && <div className="modal-backdrop" onClick={() => setSettings(false)}><section className="settings" onClick={event => event.stopPropagation()} aria-label="Настройки" role="dialog" aria-modal="true"><button className="close" onClick={() => setSettings(false)} aria-label="Закрыть">×</button><span className="eyebrow">SNAPTEXT</span><h2>Устройство и захват</h2><label>Монитор<select value={monitor} onChange={event => setMonitor(Number(event.target.value))}>{monitors.length ? monitors.map(item => <option key={item.index} value={item.index}>{item.name}</option>) : <option value={0}>Выбор через системный диалог</option>}</select></label><p>Снимок: <kbd>Ctrl+Shift+S</kbd><br />Снимок с OCR: <kbd>Ctrl+Shift+T</kbd></p><p>Движок: <code>{status?.engine || 'Не проверен'}</code></p><p>Модели: <code>{status?.models || 'Системный каталог Tesseract'}</code></p><p>Данные: <code>{status?.data_directory}</code></p>{status?.warnings.map((warning, i) => <p className="warning" key={i}>{warning}</p>)}<p className="subtle">Блюр снижает читаемость, но не гарантирует необратимого удаления секрета. После изменения снимка прежний OCR-текст очищается.</p></section></div>}
  </div>;
}
