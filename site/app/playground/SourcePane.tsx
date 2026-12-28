import { useRef, useState } from 'react';
import Link from 'next/link';
import { BookOpen, Copy, FileCode2, FolderOpen, RotateCcw, TriangleAlert } from 'lucide-react';
import { doc } from '../../src/paths';
import type { Diagnostic } from '../../worker/protocol';
import { maxLength, type Compiler } from './compiler';
import type { DocumentState, Sample } from './documents';
import Editor, { type EditorHandle } from './Editor';

interface SourcePaneProps {
  compiler: Compiler;
  samples: Sample[];
  active: DocumentState;
  filename: string;
  source: string;
  messages: Diagnostic[];
  error: boolean;
  onChange: (text: string) => void;
  open: (filename: string, source: string) => void;
  notify: (message: string) => void;
  copy: () => void;
  retry?: () => void;
}

export default function SourcePane({
  compiler, samples, active, filename, source, messages, error, onChange, open, notify, copy, retry,
}: SourcePaneProps) {
  const { sample, initial } = active;
  const [cursor, setCursor] = useState({ line: 1, column: 1 });
  const editor = useRef<EditorHandle>(null);
  const fileInput = useRef<HTMLInputElement>(null);

  async function openFile(event: React.ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) return;
    try {
      if (file.size > maxLength * 4) return notify('File too large for the playground.');
      const text = await file.text();
      if (text.length > maxLength) return notify('File too large for the playground.');
      if (editor.current) open(file.name, text.replaceAll('\r\n', '\n'));
    } catch {
      notify('Could not read the file.');
    }
  }

  const kind = source.match(/^[\w-]+/m)?.[0];
  const reference = samples.find(entry => !entry.local && entry.kind === kind);
  const reset = sample.local ? 'Reset to opened file' : 'Reset to original example';
  return (
    <section className="editor-pane" aria-label="Editor">
      <div className="pane-bar">
        <h2><FileCode2 /><span>{filename}.d6s</span>{source !== sample.source && <i title="Edited" />}</h2>
        <input type="file" accept=".d6s,text/plain" ref={fileInput} hidden onChange={openFile} />
        <button title="Open a local file" aria-label="Open a local file" onClick={() => fileInput.current?.click()}><FolderOpen /></button>
        <button title="Copy source" aria-label="Copy source" onClick={copy}><Copy /></button>
        <button title={reset} aria-label={reset} disabled={source === sample.source}
          onClick={() => editor.current?.replace(sample.source)}><RotateCcw /></button>
      </div>
      <Editor ref={editor} initial={initial} compiler={compiler} onChange={onChange} onCursor={setCursor} />
      {messages.length > 0 && <div className="diagnostics" data-error={error} role="alert">
        {messages.map((item, index) => {
          const action = item.line ? () => editor.current?.jump(item) : retry;
          const message = <>
            <TriangleAlert /><span>{item.line && <strong>Line {item.line} · </strong>}{item.message}
              {item.help && <small>{item.help}</small>}{retry && <strong> Retry</strong>}</span>
          </>;
          return action ? <button key={index} onClick={action}>{message}</button> : <p key={index}>{message}</p>;
        })}
      </div>}
      <footer>
        <span>Ln {cursor.line}, Col {cursor.column}</span>
        <Link href={doc(reference ? 'kinds/' + kind : 'language')}><BookOpen />{reference?.label || 'Language'} syntax</Link>
      </footer>
    </section>
  );
}
