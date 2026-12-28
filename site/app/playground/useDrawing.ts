import { useEffect, useRef, useState } from 'react';
import type { Diagnostic, Drawing, ThemeChoice } from '../../worker/protocol';
import type { Compiler } from './compiler';
import type { Sample } from './documents';

interface Output {
  source: string;
  theme: ThemeChoice;
  attempt: number;
  drawing?: Drawing;
  error?: Diagnostic;
  retryable?: boolean;
}

export function useDrawing(compiler: Compiler, source: string, theme: ThemeChoice, original: Sample) {
  const lock = useRef(original.lock);
  const [attempt, setAttempt] = useState(0);
  const first = useRef(true);
  const [output, setOutput] = useState<Output>();
  const busy = output?.source !== source || output.theme !== theme || output.attempt !== attempt;

  useEffect(() => {
    let cancelled = false;
    const timeout = setTimeout(async () => {
      first.current = false;
      if (source === original.source) lock.current = original.lock;
      const result = await compiler.render(source, theme === 'source' ? null : theme, lock.current);
      if (cancelled || !result) return;

      if ('error' in result) {
        setOutput(previous => ({
          source, theme, attempt, error: result.error, drawing: previous?.drawing,
          retryable: 'retryable' in result && result.retryable,
        }));
      } else {
        if (result.lock) lock.current = result.lock;
        setOutput({ source, theme, attempt, drawing: result });
      }
    }, first.current ? 0 : 180);
    return () => {
      cancelled = true;
      clearTimeout(timeout);
    };
  }, [compiler, source, theme, attempt, original]);

  const error = busy ? undefined : output?.error;
  return {
    busy,
    drawing: output?.drawing,
    error,
    messages: busy ? [] : error ? [error] : output?.drawing?.warnings ?? [],
    retry: !busy && output?.retryable ? () => setAttempt(n => n + 1) : undefined,
  };
}
