'use client';

import { useEffect, useRef, useState } from 'react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { Menu, X } from 'lucide-react';
import Wordmark from './Wordmark';
import { doc, repo } from '../src/paths.ts';
import type { Sections } from '../src/docs';
import Search from './Search';

export default function ManualNavigation({ sections, children }: { sections: Sections; children: React.ReactNode }) {
  const path = usePathname().replace(/^\/docs\/?/, '').replace(/\/$/, '');
  const [open, setOpen] = useState(false);
  const menu = useRef<HTMLButtonElement>(null);
  const nav = useRef<HTMLElement>(null);

  useEffect(() => {
    setOpen(false);
    const panel = nav.current;
    const active = panel?.querySelector('[aria-current]');
    if (!panel || !active) return;
    const details = active.closest('details');
    if (details) details.open = true;
    const y = active.getBoundingClientRect().top - panel.getBoundingClientRect().top;
    if (y < 0 || y > panel.clientHeight - 65) panel.scrollTop += y - 140;
  }, [path]);

  useEffect(() => {
    if (!open) return;
    nav.current?.querySelector<HTMLElement>('[aria-current]')?.focus();
    const controller = new AbortController();
    const { signal } = controller;
    const outside = (event: Event) => {
      if (!(event.target instanceof Node)) return;
      if (!menu.current?.contains(event.target) && !nav.current?.contains(event.target)) setOpen(false);
    };
    document.addEventListener('pointerdown', outside, { signal });
    document.addEventListener('focusin', outside, { signal });
    document.addEventListener('keydown', event => {
      if (event.key === 'Escape') {
        setOpen(false);
        menu.current?.focus();
      }
    }, { signal });
    return () => controller.abort();
  }, [open]);

  return <>
    <Link className="skip" href={doc(path) + '#content'}>Skip to content</Link>
    <header><div>
      <Wordmark />
      <Link className="section-title" href={doc()}>Documentation</Link>
      <Search />
      <button ref={menu} id="menu" aria-label="Navigation" aria-expanded={open} aria-controls="sections"
        onClick={() => setOpen(!open)}>{open ? <X size={20} /> : <Menu size={20} />}</button>
      <Link className="home" href="/playground/" prefetch={false}>Playground</Link>
      <Link className="home" href="/#examples">Examples</Link>
      <a className="home" href={repo}>GitHub ↗</a>
    </div></header>
    <div className="layout">
      <nav ref={nav} id="sections" className={open ? 'open' : undefined} aria-label="Documentation">
        <Link className="mobile-playground" href="/playground/" prefetch={false}>Playground</Link>
        {Object.entries(sections).map(([name, list]) => {
          const links = list.map(([key, label]) => <Link key={key} href={doc(key)} prefetch={false}
            aria-current={key === path ? 'page' : undefined} onClick={() => setOpen(false)}>{label}</Link>);
          if (name === 'Getting started' || name === 'Reference') return <div key={name}><strong>{name}</strong>{links}</div>;
          return <details key={name} open={list.some(([key]) => key === path)}>
            <summary>{name}</summary>{links}
          </details>;
        })}
      </nav>
      {children}
    </div>
  </>;
}
