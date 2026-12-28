'use client';

import Link from 'next/link';
import { doc } from '../src/paths.ts';
import { useEffect, useState } from 'react';

import type { Heading } from '../src/docs';

export default function Contents({ headings, path }: { headings: Heading[]; path: string }) {
  const [active, setActive] = useState<string>();
  useEffect(() => {
    const targets = headings.map(({ id }) => document.getElementById(id));
    function update() {
      const bottom = scrollY > 0 && scrollY + innerHeight >= document.documentElement.scrollHeight - 2;
      const selected = bottom ? targets.length - 1 : targets.findLastIndex(el => !!el && el.getBoundingClientRect().top <= 122);
      setActive(headings[selected]?.id);
    }
    update();
    window.addEventListener('scroll', update, { passive: true });
    return () => window.removeEventListener('scroll', update);
  }, [headings]);

  if (!headings.length) return null;
  return <>
    <strong>On this page</strong>
    {headings.map(({ id, text }) => <Link key={id} prefetch={false} href={doc(path) + '#' + id} className={active === id ? 'active' : undefined}>{text}</Link>)}
  </>;
}
