import { useEffect, useRef, useState } from 'react';
import { imagePoint, rectangle, selectionRect, type Point } from './editor';

export function RegionSelection({ source, onSelect, onCancel }: {source:string; onSelect:(png:string)=>void; onCancel:()=>void}) {
  const image = useRef<HTMLImageElement>(null);
  const start = useRef<Point | null>(null);
  const [end, setEnd] = useState<Point | null>(null);
  const [origin, setOrigin] = useState<Point | null>(null);
  const [error, setError] = useState('');
  useEffect(() => { const key = (event: KeyboardEvent) => { if (event.key === 'Escape') { event.stopImmediatePropagation(); onCancel(); } }; window.addEventListener('keydown',key,true); return () => window.removeEventListener('keydown',key,true); },[onCancel]);
  const bounds = origin && end ? rectangle(origin,end) : null;
  return <div className="region-overlay" role="dialog" aria-label="Выделение области экрана">
    <img src={source} ref={image} draggable={false} alt="Экран для выбора области" />
    <div className="region-input" onPointerDown={event => {
      if(event.button !== 0 || !image.current?.complete) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      start.current={x:event.clientX,y:event.clientY};setOrigin(start.current);setEnd(start.current);
    }} onPointerMove={event => {if(start.current) setEnd({x:event.clientX,y:event.clientY});}}
    onPointerUp={event => {
      const img=image.current, first=start.current;start.current=null;
      if(!img || !first) return;
      const frame=img.getBoundingClientRect();
      const r=selectionRect(imagePoint(first.x,first.y,frame,img.naturalWidth,img.naturalHeight),imagePoint(event.clientX,event.clientY,frame,img.naturalWidth,img.naturalHeight),img.naturalWidth,img.naturalHeight);
      if(!r){setOrigin(null);setEnd(null);return;}
      try {const canvas=document.createElement('canvas');canvas.width=r.width;canvas.height=r.height;canvas.getContext('2d')!.drawImage(img,r.x,r.y,r.width,r.height,0,0,r.width,r.height);onSelect(canvas.toDataURL('image/png'));}catch(failure){setError(String(failure));}
    }} onPointerCancel={()=>{start.current=null;setOrigin(null);setEnd(null);}} />
    {bounds && <div className="region-box" style={{left:bounds.x,top:bounds.y,width:bounds.width,height:bounds.height}}><span>{Math.round(bounds.width)} × {Math.round(bounds.height)}</span></div>}
    <div className="region-instructions">Выделите область мышью · отпустите для захвата · Esc — отмена {error && <span>{error}</span>}</div>
    <button className="region-cancel" onClick={onCancel}>Отмена · Esc</button>
  </div>;
}
