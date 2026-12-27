import { useRef, useState } from 'react';
import { Check, ChevronDown, FileCode2, LayoutGrid, Search, X } from 'lucide-react';
import type { Sample } from './documents';
import { kindIcons } from '../../src/kind-icons';

export default function Examples({ samples, current, onSelect }: {
  samples: Sample[];
  current: Sample;
  onSelect: (sample: Sample) => void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState('');
  const [open, setOpen] = useState(false);
  const matches = !open ? [] : samples.filter(({ title, kind, file, label }) =>
    [title, kind, file, label].join(' ').toLowerCase().includes(query.trim().toLowerCase()));

  function select(sample: Sample) {
    dialog.current?.close();
    onSelect(sample);
  }

  return <>
    <button className="examples-button" aria-haspopup="dialog" onClick={() => {
      setOpen(true);
      dialog.current?.showModal();
      search.current?.focus();
    }}><LayoutGrid />Examples<ChevronDown /></button>
    <dialog aria-label="Examples" className="picker" ref={dialog} onClose={() => { setOpen(false); setQuery(''); }}
      onClick={event => { if (event.target === dialog.current) dialog.current?.close(); }}>
      <div>
        <div className="search-bar">
          <Search />
          <input ref={search} type="search" placeholder="Search examples by title or diagram type" value={query}
            aria-label="Search examples" onChange={event => setQuery(event.target.value)}
            onKeyDown={event => {
              if (event.key === 'Enter' && matches.length) select(matches[0]);
              if (event.key === 'ArrowDown') dialog.current?.querySelector<HTMLButtonElement>('.matches button')?.focus();
            }} />
          <button aria-label="Close examples" onClick={() => dialog.current?.close()}><X /></button>
        </div>
        {open && <div className="matches" key={query} onKeyDown={event => {
          if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            if (!(event.target instanceof HTMLButtonElement)) return;
            event.preventDefault();
            const next = event.key === 'ArrowDown' ? event.target.nextElementSibling
              : event.target.previousElementSibling ?? search.current;
            if (next instanceof HTMLElement) next.focus();
          }
        }}>
          {matches.map(sample => <button key={sample.file} aria-current={sample === current} onClick={() => select(sample)}>
            {sample.local ? <FileCode2 /> : <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
              <path d={kindIcons[sample.kind]} />
            </svg>}
            <span>{sample.title}</span>
            {sample === current && <Check />}
            <small>{sample.label}</small>
          </button>)}
          {!matches.length && <p>No examples match your search.</p>}
        </div>}
      </div>
    </dialog>
  </>;
}
