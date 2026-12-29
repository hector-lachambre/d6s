import Link from 'next/link';
import Wordmark from '../components/Wordmark';
import { doc } from '../src/paths.ts';

export const metadata = {
  title: { absolute: 'Page not found | d6s' },
  alternates: { canonical: null },
};

export default function NotFound() {
  return <main className="not-found">
    <Wordmark />
    <h1>Page not found</h1>
    <p>This address does not exist, or the page has moved.</p>
    <nav aria-label="Main">
      <Link href={doc()}>Documentation</Link>
      <Link href={doc('kinds')}>Diagram types</Link>
      <Link href="/playground/" prefetch={false}>Playground</Link>
    </nav>
  </main>;
}
