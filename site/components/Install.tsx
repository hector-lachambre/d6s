'use client';

import { useState, useEffect } from 'react';
import Link from 'next/link';
import { asset } from '../src/paths.ts';
import Copy from './Copy';

const archives: Record<string, string> = {
  'linux-x64': 'x86_64-unknown-linux-gnu.tar.gz',
  'linux-arm64': 'aarch64-unknown-linux-gnu.tar.gz',
  'darwin-arm64': 'aarch64-apple-darwin.tar.gz',
  'darwin-x64': 'x86_64-apple-darwin.tar.gz',
  'win32-x64': 'x86_64-pc-windows-msvc.zip'
};
const releases = 'https://github.com/hector-lachambre/d6s/releases/latest/download/d6s-';
const cargo = 'cargo install --locked --git https://github.com/hector-lachambre/d6s';
const build = 'd6s build order-processing.d6s --png';

export default function Install() {
  const [platform, setPlatform] = useState('linux-x64');
  useEffect(() => {
    if (navigator.platform.startsWith('Win')) setPlatform('win32-x64');
    else if (navigator.platform.startsWith('Mac')) setPlatform('darwin-arm64');
    else if (/aarch64|arm64/i.test(navigator.platform)) setPlatform('linux-arm64');
  }, []);

  return (
    <section id="install" aria-labelledby="install-title" className="wrap">
      <div className="section-head">
        <h2 id="install-title">Get started</h2>
        <a href="https://github.com/hector-lachambre/d6s/releases/latest">Latest release<svg viewBox="0 0 24 24"><use href="#external"/></svg></a>
      </div>
      <div className="steps">
        <div>
          <h3>Install d6s</h3>
          <div className="platform">
            <noscript>Linux · x64</noscript>
            <select value={platform} onChange={event => setPlatform(event.target.value)} id="platform" aria-label="Operating system and architecture">
              <option value="linux-x64">Linux · x64</option>
              <option value="linux-arm64">Linux · ARM64</option>
              <option value="darwin-arm64">macOS · Apple Silicon</option>
              <option value="darwin-x64">macOS · Intel</option>
              <option value="win32-x64">Windows · x64</option>
            </select>
            <a className="button primary" id="compiler" href={releases + archives[platform]}>
              <svg viewBox="0 0 24 24"><use href="#download"/></svg>Download CLI
            </a>
          </div>
          <p>Extract the archive and add the folder containing <code id="binary">{platform.startsWith('win32') ? 'd6s.exe' : 'd6s'}</code> to your <code>PATH</code>.</p>
          <details>
            <summary>VS Code extension</summary>
            <p>The extension includes the compiler and a live preview. <a id="extension" href={releases + 'vscode-' + platform + '.vsix'}>Download the VSIX</a> for the system selected above. In VS Code, run <strong>Extensions: Install from VSIX...</strong> and select the file.</p>
          </details>
          <details>
            <summary>Install with Cargo</summary>
            <div className="command">
              <code id="cargo">{cargo}</code>
              <Copy text={cargo} target="cargo" label="Copy install command" />
            </div>
          </details>
        </div>
        <div>
          <h3>Build your first diagram</h3>
          <p className="source-download">Save <a id="download-source" href={asset('examples/order-processing.d6s')} download="order-processing.d6s">order-processing.d6s<svg viewBox="0 0 24 24"><use href="#download"/></svg></a> and run this command in the same folder.</p>
          <div className="command">
            <code id="build">{build}</code>
            <Copy text={build} target="build" label="Copy build command" />
          </div>
          <p>The SVG and PNG appear next to the source file. Commit <code>order-processing.d6s.lock</code> to preserve the layout across machines and compiler updates.</p>
          <Link href="/docs/language/">Language reference<svg viewBox="0 0 24 24"><use href="#external"/></svg></Link>
        </div>
      </div>
    </section>
  );
}
