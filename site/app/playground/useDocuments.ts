import { useEffect, useState } from 'react';
import { useSearchParams } from 'next/navigation';
import { asset } from '../../src/paths';
import type { ThemeChoice } from '../../worker/protocol';
import { type Sample, fromLocation, importSample, openSample, readImports } from './documents';

export function useDocuments(samples: Sample[]) {
  const params = useSearchParams();
  const [files, setFiles] = useState(readImports);
  const [active, setActive] = useState(() => {
    // A client navigation renders the destination before updating the address bar.
    const url = new URL(location.href);
    if (url.pathname !== asset('playground/')) url.hash = '';
    url.search = params.toString();
    return fromLocation([...samples, ...files], url);
  });

  useEffect(() => {
    const read = () => {
      const local = readImports();
      setFiles(local);
      setActive(fromLocation([...samples, ...local], new URL(location.href)));
    };
    window.addEventListener('hashchange', read);
    window.addEventListener('popstate', read);
    return () => {
      window.removeEventListener('hashchange', read);
      window.removeEventListener('popstate', read);
    };
  }, [samples]);

  function select(sample: Sample, theme: ThemeChoice) {
    if (sample === active.sample && !active.shared) return;
    const url = new URL(location.href);
    url.searchParams.set('example', sample.file);
    url.hash = '';
    history.replaceState(null, '', url);
    setActive(openSample(sample, theme));
  }

  function open(filename: string, source: string) {
    const file = importSample(filename, source);
    setFiles(previous => [file, ...previous]);
    select(file, 'source');
  }

  return { active, files, select, open };
}
