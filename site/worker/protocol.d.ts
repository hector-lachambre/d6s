export type Theme = 'light' | 'dark';
export type ThemeChoice = Theme | 'source';

export interface Position {
  line: number;
  column: number;
}

export interface Diagnostic {
  message: string;
  help?: string | null;
  line?: number | null;
  column?: number | null;
  length?: number | null;
}

export interface Drawing {
  svg: string;
  interactive: string | null;
  canvas: string;
  theme: Theme;
  lock: string | null;
  warnings: Diagnostic[];
}

export type RenderResult = Drawing | { error: Diagnostic };

export interface Completions {
  start: number;
  options: { label: string; detail: string; info: string; snippet: string }[];
}

export type Request =
  | { kind: 'render'; source: string; theme: Theme | null; lock: string | null }
  | { kind: 'complete'; source: string; position: Position };

export type Reply =
  | { id: number; kind: 'render'; result: RenderResult }
  | { id: number; kind: 'complete'; result: Completions }
  | { id: number; kind: 'failed'; stage: 'init' | 'runtime' };
