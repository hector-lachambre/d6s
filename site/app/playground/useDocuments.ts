import { useEffect, useState } from 'react';
import type { ThemeChoice } from '../../worker/protocol';
import { type DocumentState, type Sample, fromLocation, importSample, openSample, readImports } from './documents';

export function useDocuments(samples: Sample[]) {
  const [active, setActive] = useState<DocumentState | null>(null);
  const [files, setFiles] = useState<Sample[]>([]);

  useEffect(() => {
    const read = () => {
      const local = readImports();
      setFiles(local);
      setActive(fromLocation([...samples, ...local], new URL(location.href)));
    };
    read();
    window.addEventListener('hashchange', read);
    window.addEventListener('popstate', read);
    return () => {
      window.removeEventListener('hashchange', read);
      window.removeEventListener('popstate', read);
    };
  }, [samples]);

  function select(sample: Sample, theme: ThemeChoice) {
    if (sample === active?.sample && !active.shared) return;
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
