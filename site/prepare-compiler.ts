import { execFileSync } from 'node:child_process';
import { join } from 'node:path';

// The compiler runs in a module worker. Limit its memory independently of the page.
const target = 'wasm32-unknown-unknown';
const metadata = execFileSync('cargo', ['metadata', '--format-version', '1', '--no-deps'], { cwd: '..', encoding: 'utf8' });
const wasm = join(JSON.parse(metadata).target_directory, target, 'release', 'd6s.wasm');
execFileSync('cargo', ['rustc', '--locked', '--release', '--lib', '--target', target, '--crate-type', 'cdylib',
  '--', '-C', 'link-arg=--max-memory=268435456'], { cwd: '..', stdio: 'inherit' });
execFileSync('wasm-bindgen', ['--target', 'web', '--out-dir', '.generated', wasm],
  { stdio: 'inherit' });
