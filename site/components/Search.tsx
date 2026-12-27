'use client';

import { useEffect, useRef, useState } from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { asset, doc } from '../src/paths.ts';

import type { SearchEntry } from '../src/docs';

function search(entries: SearchEntry[], query: string) {
  const terms = query.split(/\s+/);
  return entries.map(item => {
    const title = [item.label, item.title, item.path].join(' ').toLowerCase();
    const body = item.text.toLowerCase();
    const section = query && item.toc.find(heading => heading.text.toLowerCase().includes(query));
    const score = (section ? 3 : 0) + terms.reduce((n, term) => n + (title.includes(term) ? 5 : body.includes(term) ? 1 : -1000), 0);
    return { item, score, section, start: Math.max(0, body.indexOf(query) - 30) };
  }).filter(hit => hit.score > 0).sort((a, b) => b.score - a.score).slice(0, 10);
}

export default function Search() {
  const pathname = usePathname();
  const dialog = useRef<HTMLDialogElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const [entries, setEntries] = useState<SearchEntry[] | null>(null);
  const [error, setError] = useState(false);
  const [value, setValue] = useState('');
  const query = value.toLowerCase().trim();
  const hits = search(entries || [], query);

  useEffect(() => { dialog.current?.close(); }, [pathname]);
  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;
    fetch(asset('docs/search.json'), { signal })
      .then(response => response.json())
      .then(setEntries)
      .catch(() => { if (!signal.aborted) setError(true); });
    function shortcut(event: KeyboardEvent) {
      if (document.querySelector('dialog[open]')) return;
      if (event.key === '/' || ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k')) {
        event.preventDefault();
        open();
      }
    }
    document.addEventListener('keydown', shortcut, { signal });
    return () => controller.abort();
  }, []);

  function open() {
    dialog.current?.showModal();
    input.current?.select();
  }

  function navigate(event: React.KeyboardEvent) {
    if (!list.current || !input.current || !(event.target instanceof HTMLElement)) return;
    if (event.key === 'Enter' && event.target === input.current) {
      event.preventDefault();
      list.current.querySelector('a')?.click();
    }
    if (['ArrowDown', 'ArrowUp'].includes(event.key)) {
      event.preventDefault();
      const options: HTMLElement[] = [input.current, ...list.current.querySelectorAll('a')];
      const next = options.indexOf(event.target) + (event.key === 'ArrowUp' ? -1 : 1);
      options[(next + options.length) % options.length].focus();
    }
  }

  return <>
    <button id="search" aria-label="Search docs" aria-haspopup="dialog" onClick={open}>
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><circle cx="10" cy="10" r="7"/><path d="M15 15L22 22"/></svg>
      <span>Search docs</span><kbd aria-hidden="true">/</kbd>
    </button>
    <dialog ref={dialog} id="finder" aria-label="Search documentation" onKeyDown={navigate}
      onClick={event => { if (event.target === dialog.current) dialog.current?.close(); }}>
      <form method="dialog">
        <input ref={input} type="search" aria-label="Search documentation" placeholder="Search guides, diagrams and options"
          autoComplete="off" value={value} onChange={event => { setValue(event.target.value); list.current!.scrollTop = 0; }} />
        <button>Close</button>
      </form>
      <span className="sr-only" role="status">{hits.length === 1 ? 'One result' : hits.length + ' results'}</span>
      <div id="results" ref={list}>
        {error ? 'Search is unavailable.' : !entries ? 'Loading index...' : !hits.length ? 'No results. Try a diagram type, option or command.' : null}
        {hits.map(({ item, section, start }) =>
          <Link key={item.path} href={doc(item.path) + (section ? '#' + section.id : '')} prefetch={false} onClick={() => dialog.current?.close()}>
            {section ? item.label + ' / ' + section.text : item.label}
            <small>{query ? item.text.slice(start, start + 135) : item.section}</small>
          </Link>)}
      </div>
    </dialog>
  </>;
}
