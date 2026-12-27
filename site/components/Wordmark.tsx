import Link from 'next/link';
import { ViewTransition } from 'react';
import { asset } from '../src/paths';

export default function Wordmark({ home = false }: { home?: boolean }) {
  return <ViewTransition name="wordmark" update="none">
    <Link className="wordmark" href={home ? '/#top' : '/'} aria-label="d6s home">
      <img src={asset('assets/brand/logo-dark.svg')} width="60" height="36" alt="d6s" />
    </Link>
  </ViewTransition>;
}
