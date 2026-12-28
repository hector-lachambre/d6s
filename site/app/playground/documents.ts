import type { ThemeChoice } from '../../worker/protocol';
import { maxLength } from './compiler.ts';

export interface Sample {
  file: string;
  source: string;
  kind: string;
  title: string;
  label: string;
  lock: string | null;
  preview?: string;
  local?: boolean;
  name?: string;
}

export interface DocumentState {
  sample: Sample;
  initial: string;
  shared: boolean;
  theme: ThemeChoice;
}

function read(key: string) {
  try {
    return sessionStorage.getItem(key);
  } catch {
    return null;
  }
}

function store(key: string, value: string | null) {
  try {
    if (value === null) sessionStorage.removeItem(key);
    else sessionStorage.setItem(key, value);
  } catch {
    // Editing remains available when storage is disabled or full.
  }
}

export function saveDraft({ sample, shared }: DocumentState, text: string) {
  if (shared || text.length > maxLength) return;
  store('d6s:' + sample.file, text === sample.source ? null : text);
}

export function openSample(sample: Sample, theme: ThemeChoice): DocumentState {
  const initial = read('d6s:' + sample.file) ?? sample.source;
  return { sample, initial, shared: false, theme: sample.local ? 'source' : theme };
}

export function fromLocation(samples: Sample[], url: URL): DocumentState {
  const file = url.searchParams.get('example');
  const sample = samples.find(item => item.file === file) ?? samples[0];
  const hash = new URLSearchParams(url.hash.slice(1));
  const initial = hash.get('code');
  if (initial === null) return openSample(sample, 'dark');
  const theme = hash.get('theme');
  return { sample, initial, shared: true, theme: theme === 'light' || theme === 'source' ? theme : 'dark' };
}

export function shareLink(sample: Sample, source: string, theme: ThemeChoice) {
  const url = new URL(location.href);
  if (sample.local) url.searchParams.delete('example');
  url.hash = new URLSearchParams({ code: source, theme }).toString();
  return url.href;
}

function localSample(file: string, title: string, source: string): Sample {
  return {
    file, title, source, name: title.replace(/\.d6s$/i, ''), local: true, lock: null,
    label: 'Local file', kind: source.match(/^[\w-]+/m)?.[0] ?? '',
  };
}

export function importSample(name: string, source: string) {
  const file = 'local-' + Date.now().toString(36);
  store('d6s:import:' + file, JSON.stringify({ title: name, source }));
  return localSample(file, name, source);
}

export function readImports(): Sample[] {
  const prefix = 'd6s:import:';
  let keys: string[];
  try {
    keys = Object.keys(sessionStorage).filter(key => key.startsWith(prefix));
  } catch {
    return [];
  }
  return keys.sort().reverse().flatMap(key => {
    try {
      const data: unknown = JSON.parse(read(key) ?? 'null');
      if (data && typeof data === 'object' && 'title' in data && typeof data.title === 'string'
        && 'source' in data && typeof data.source === 'string') {
        return [localSample(key.slice(prefix.length), data.title, data.source)];
      }
    } catch { /* Ignore a corrupt entry without discarding the other files. */ }
    return [];
  });
}
