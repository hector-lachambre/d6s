import { useEffect, useImperativeHandle, useRef } from 'react';
import { EditorState } from '@codemirror/state';
import { EditorView, highlightActiveLine, highlightActiveLineGutter, keymap, lineNumbers } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { bracketMatching, HighlightStyle, StreamLanguage, syntaxHighlighting } from '@codemirror/language';
import { autocompletion, closeBrackets, closeBracketsKeymap, snippetCompletion } from '@codemirror/autocomplete';
import { tags } from '@lezer/highlight';

const language = StreamLanguage.define({
  startState: () => ({ classes: false, first: true }),
  token(stream, state) {
    if (stream.sol()) state.first = true;
    if (stream.eatSpace()) return null;
    const first = state.first;
    state.first = false;
    if (first && stream.match(/^classes\b/, false)) state.classes = true;
    if (state.classes && stream.match(/^#(?= \w+\s*(?:[:(\[#]|$))/)) return 'operator';
    if (stream.match(/^#.*/)) return 'comment';
    if (stream.match(/^"(?:\\.|[^"\\])*"?/)) return 'string';
    if (stream.match(/^[-.<=>]+>/)) return 'operator';
    if (stream.match(/^[\w-]+(?=:)/)) return 'propertyName';
    if (stream.match(/^-?\d+(\.\d+)?\b/)) return 'number';
    if (stream.match(/^[\w-]+/)) return first ? 'keyword' : null;
    stream.next();
    return null;
  },
  languageData: { commentTokens: { line: '#' } },
});

const colors = HighlightStyle.define([
  { tag: tags.keyword, color: '#84baff', fontWeight: '600' },
  { tag: tags.operator, color: '#c4a4ff' },
  { tag: tags.comment, color: '#859ab5' },
  { tag: tags.string, color: '#8cdecb' },
  { tag: tags.propertyName, color: '#b7adff' },
  { tag: tags.number, color: '#ffc991' },
]);

// Rust positions count Unicode scalar values. CodeMirror offsets count UTF-16 code units.
function offset(line, column) {
  return line.from + Array.from(line.text).slice(0, column - 1).join('').length;
}

function position(state, pos) {
  const line = state.doc.lineAt(pos);
  return { line: line.number, column: Array.from(line.text.slice(0, pos - line.from)).length + 1 };
}

function suggestions(compiler) {
  return async context => {
    if (!context.explicit && !context.matchBefore(/[\w-]+$/)) return null;
    const { state, pos } = context;
    const result = await compiler.complete(state.doc.toString(), position(state, pos));
    if (context.aborted || !result?.options?.length) return null;
    return {
      from: offset(state.doc.lineAt(pos), result.start),
      options: result.options.map(({ snippet, ...option }) =>
        snippetCompletion(snippet.replace(/\$(\d+)/g, (_, n) => '$' + '{' + n + '}'), option)),
    };
  };
}

export default function Editor({ ref, compiler, initial, onChange, onCursor }) {
  const container = useRef(null);
  const view = useRef(null);

  useImperativeHandle(ref, () => ({
    replace(text) {
      const editor = view.current;
      editor.dispatch({ changes: { from: 0, to: editor.state.doc.length, insert: text }, selection: { anchor: 0 }, scrollIntoView: true });
      editor.focus();
    },
    jump({ line, column, length }) {
      const editor = view.current;
      const row = editor.state.doc.line(Math.min(line, editor.state.doc.lines));
      editor.dispatch({
        selection: { anchor: offset(row, column), head: offset(row, column + length) },
        scrollIntoView: true,
      });
      editor.focus();
    },
  }), []);

  useEffect(() => {
    const editor = new EditorView({
      parent: container.current,
      doc: initial,
      extensions: [
        lineNumbers(), highlightActiveLineGutter(), highlightActiveLine(), history(), language,
        syntaxHighlighting(colors), bracketMatching(), closeBrackets(), EditorView.lineWrapping,
        EditorView.darkTheme.of(true), EditorState.tabSize.of(2),
        EditorView.contentAttributes.of({ 'aria-label': 'Diagram source', tabindex: '0', spellcheck: 'false' }),
        autocompletion({ override: [suggestions(compiler)], maxRenderedOptions: 30 }),
        keymap.of([...closeBracketsKeymap, ...defaultKeymap, ...historyKeymap, indentWithTab]),
        EditorView.updateListener.of(update => {
          if (update.docChanged) onChange(update.state.doc.toString());
          if (update.selectionSet || update.docChanged) onCursor(position(update.state, update.state.selection.main.head));
        }),
      ],
    });
    view.current = editor;
    return () => editor.destroy();
  }, [compiler, initial, onChange, onCursor]);

  return <div className="source-editor" ref={container} />;
}
