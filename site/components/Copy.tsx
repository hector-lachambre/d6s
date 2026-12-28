'use client';

import { useState, useEffect, useRef } from 'react';

export default function Copy({ text, target, label, icon, children }: {
  text: string;
  target?: string;
  label?: string;
  icon?: string;
  children?: React.ReactNode;
}) {
  const [message, setMessage] = useState('');
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);

  async function copy() {
    try {
      await navigator.clipboard.writeText(text);
      setMessage(icon ? 'Copied ' + text : 'Copied to clipboard');
    } catch {
      window.prompt('Copy this text', text);
      return;
    }
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setMessage(''), 1800);
  }

  return <>
    <button type="button" data-copy={target} data-icon={icon} aria-label={label} title={label} onClick={copy}>
      {children ?? <svg viewBox="0 0 24 24"><use href={message ? '#check' : '#copy'} /></svg>}
    </button>
    <span className="notice" role="status">{message}</span>
  </>;
}
