// The code editor: CodeMirror 6 with Kova's colors (the same words the VS Code extension colors).
import { EditorState } from '@codemirror/state';
import { EditorView, keymap, lineNumbers, highlightActiveLine, drawSelection, placeholder } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab, toggleComment } from '@codemirror/commands';
import { closeBrackets, closeBracketsKeymap, autocompletion, completionKeymap, acceptCompletion } from '@codemirror/autocomplete';
import { StreamLanguage, HighlightStyle, syntaxHighlighting, indentOnInput, bracketMatching, indentService, indentUnit } from '@codemirror/language';
import { setDiagnostics } from '@codemirror/lint';
import { tags as t, highlightTree, classHighlighter } from '@lezer/highlight';

const KEYWORDS = new Set('fn let var if else while for in match return break continue struct enum interface import extend type public private test require ensure check mode step is move copy self from async'.split(' '));
const ATOMS = new Set(['true', 'false', 'none', 'ok', 'err']);
const TYPES = new Set('Int Int8 Int16 Int32 UInt8 UInt16 UInt32 UInt64 Float Bool Char String BigInt Date DateTime Nothing List Map Set'.split(' '));

const kova = StreamLanguage.define({
  name: 'kova',
  startState: () => ({ afterFn: false }),
  token(stream, state) {
    if (stream.eatSpace()) return null;
    if (stream.match('//')) {
      stream.skipToEnd();
      return 'comment';
    }
    if (stream.match('"')) {
      let depth = 0;
      while (!stream.eol()) {
        const c = stream.next();
        if (c === '\\') stream.next();
        else if (c === '{') depth++;
        else if (c === '}') depth--;
        else if (c === '"' && depth <= 0) break;
      }
      return 'string';
    }
    if (stream.match(/'(\\.|[^'\\])'/)) return 'string';
    if (stream.match(/\d[\d_]*(\.\d[\d_]*)?([eE][+-]?\d+)?/)) return 'number';
    if (stream.match(/:=|\+=|-=|\*=|\/=|->|=>|\.\.=?|&&|\|\||!=|<=|>=|[=<>+\-*/%!?|&]/)) return 'operator';
    const word = stream.match(/[\p{L}_][\p{L}\p{N}_]*/u);
    if (word) {
      const w = word[0];
      const wasFn = state.afterFn;
      state.afterFn = w === 'fn';
      if (wasFn) return 'def';
      if (KEYWORDS.has(w)) return 'keyword';
      if (ATOMS.has(w)) return 'atom';
      if (TYPES.has(w) || /^\p{Lu}/u.test(w)) return 'typeName';
      return stream.match(/^(?=\()/, false) ? 'variableName.function' : 'variableName';
    }
    stream.next();
    return null;
  },
  languageData: {
    closeBrackets: { brackets: ['(', '[', '{', '"', "'"] },
    commentTokens: { line: '//' },
    indentOnInput: /^\s*[}\])]$/,
  },
});

// A block opens with `{` and closes with `}`: the next line is indented one step more after an opening line,
// and a line that starts with a closing bracket goes back one step.
const STEP = 4;
const indenter = indentService.of((ctx, pos) => {
  const real = ctx.state.doc.lineAt(pos); // `ctx.lineAt` may be a simulated line (a break not made yet)
  const closing = /^\s*[}\])]/.test(ctx.lineAt(pos, -1).text);
  const written = real.text.slice(0, pos - real.from);
  let before = null;
  if (!closing && written.trim()) before = written; // Enter at the end of a written line
  else {
    for (let n = real.number - 1; n >= 1 && before === null; n--) {
      const prev = ctx.state.doc.line(n).text;
      if (prev.trim()) before = prev;
    }
  }
  if (before === null) return 0;
  let indent = /^ */.exec(before)[0].length;
  if (/[{(\[]$/.test(before.replace(/\/\/.*$/, '').trimEnd())) indent += STEP;
  if (closing) indent -= STEP;
  return Math.max(indent, 0);
});

// Suggestions: the words of the language, plus every name already written in the program.
const WORDS = [...KEYWORDS, ...ATOMS, ...TYPES, 'print', 'main'];
// Offered after a dot: the everyday methods of numbers, texts, lists and maps.
const METHODS = 'to_string to_int to_float to_upper to_lower length trim split words chars lines contains starts_with ends_with replace find repeat join reversed padded add remove sorted filter map fold each any all keys values abs pow sqrt min max floor ceil round div_euclid rem_euclid divmod gcd'.split(' ');
function suggest(ctx) {
  const word = ctx.matchBefore(/[\p{L}_][\p{L}\p{N}_]*/u);
  if (!word || (word.from === word.to && !ctx.explicit)) return null;
  if (word.to - word.from < 2 && !ctx.explicit) return null;
  const seen = new Set(WORDS);
  const local = [];
  for (const m of ctx.state.doc.toString().matchAll(/[\p{L}_][\p{L}\p{N}_]*/gu)) {
    if (m.index === word.from || seen.has(m[0]) || m[0].length < 3) continue;
    seen.add(m[0]);
    local.push(m[0]);
  }
  if (ctx.state.sliceDoc(word.from - 1, word.from) === '.') {
    return { from: word.from, options: METHODS.map((label) => ({ label, type: 'method' })), validFor: /^[\p{L}\p{N}_]*$/u };
  }
  return {
    from: word.from,
    options: [
      ...WORDS.map((label) => ({ label, type: KEYWORDS.has(label) ? 'keyword' : /^\p{Lu}/u.test(label) ? 'type' : 'text' })),
      ...local.map((label) => ({ label, type: 'variable' })),
    ],
    validFor: /^[\p{L}\p{N}_]*$/u,
  };
}

const colors = HighlightStyle.define([
  { tag: t.keyword, color: 'var(--c-keyword)', fontWeight: '600' },
  { tag: [t.typeName], color: 'var(--c-type)' },
  { tag: t.string, color: 'var(--c-string)' },
  { tag: t.number, color: 'var(--c-number)' },
  { tag: t.comment, color: 'var(--c-comment)', fontStyle: 'italic' },
  { tag: t.atom, color: 'var(--c-number)' },
  { tag: t.operator, color: 'var(--c-operator)' },
  { tag: t.definition(t.variableName), color: 'var(--c-function)', fontWeight: '600' },
  { tag: t.function(t.variableName), color: 'var(--c-function)' },
]);

const theme = EditorView.theme({
  '&': { height: '100%', backgroundColor: 'transparent', color: 'var(--ink)' },
  '&.cm-focused': { outline: 'none' },
  '.cm-scroller': { fontFamily: 'var(--mono)', fontSize: '16px', lineHeight: '1.65', overflow: 'auto' },
  '.cm-content': { padding: '0.9rem 0', caretColor: 'var(--facet)' },
  '.cm-line': { padding: '0 1rem 0 0.5rem' },
  '.cm-gutters': { backgroundColor: 'transparent', color: 'var(--ink-faint)', border: 'none', paddingLeft: '0.4rem' },
  '.cm-activeLine': { backgroundColor: 'var(--line-active)' },
  '&.has-selection .cm-activeLine': { backgroundColor: 'transparent' },
  '.cm-activeLineGutter': { backgroundColor: 'transparent', color: 'var(--ink)' },
  '.cm-selectionBackground, &.cm-focused .cm-selectionBackground': { backgroundColor: 'var(--selection) !important' },
  '.cm-cursor': { borderLeftColor: 'var(--facet)', borderLeftWidth: '2px' },
  '.cm-tooltip': { backgroundColor: 'var(--panel)', color: 'var(--ink)', border: '1px solid var(--line)', borderRadius: '8px', overflow: 'hidden' },
  // The error tooltip stays under the pointer long enough to select its text.
  '.cm-tooltip-hover': { userSelect: 'text', cursor: 'text', marginTop: '-2px', paddingTop: '2px' },
  '.cm-diagnostic': { userSelect: 'text', whiteSpace: 'pre-wrap' },
  '.cm-tooltip-autocomplete ul': { fontFamily: 'var(--mono)', fontSize: '15px' },
  '.cm-tooltip-autocomplete ul li': { padding: '0.15rem 0.7rem' },
  '.cm-tooltip-autocomplete ul li[aria-selected]': { backgroundColor: 'var(--selection)', color: 'var(--ink)' },
  '.cm-matchingBracket': { backgroundColor: 'var(--selection)', outline: 'none' },
  '.cm-lintRange-error': { backgroundImage: 'none', textDecoration: 'underline wavy var(--bad)', textUnderlineOffset: '4px' },
});

export function makeEditor(parent, { doc, onRun, onChange, label }) {
  const view = new EditorView({
    parent,
    state: EditorState.create({
      doc,
      extensions: [
        lineNumbers(),
        history(),
        // On touch screens the system draws the selection: its handles then sit where the text is.
        ...(matchMedia('(pointer: coarse)').matches ? [] : [drawSelection()]),
        highlightActiveLine(),
        indentOnInput(),
        indentUnit.of(' '.repeat(STEP)),
        indenter,
        bracketMatching(),
        closeBrackets(),
        autocompletion({ override: [suggest], icons: false, defaultKeymap: true }),
        kova,
        syntaxHighlighting(colors),
        theme,
        EditorView.contentAttributes.of({ 'aria-label': label, spellcheck: 'false', autocapitalize: 'off', autocorrect: 'off' }),
        keymap.of([
          { key: 'Mod-Enter', run: () => (onRun(), true) },
          { key: 'Mod-/', run: toggleComment },
          ...closeBracketsKeymap,
          ...completionKeymap,
          // Tab takes the suggestion when the list is open, and indents otherwise.
          { key: 'Tab', run: acceptCompletion },
          indentWithTab,
          ...defaultKeymap,
          ...historyKeymap,
        ]),
        EditorView.updateListener.of((u) => u.docChanged && onChange?.(u.state.doc.toString())),
        // The drawn selection sits behind the active line's background: with a selection, drop that background.
        EditorView.updateListener.of((u) => u.view.dom.classList.toggle('has-selection', !u.state.selection.main.empty)),
      ],
    }),
  });
  return {
    get: () => view.state.doc.toString(),
    set(text) {
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text }, selection: { anchor: 0 } });
    },
    focus: () => view.focus(),
    // Underlines what the compiler complained about.
    mark(diags) {
      const doc = view.state.doc;
      const found = diags
        .filter((d) => d.line >= 1 && d.line <= doc.lines)
        .map((d) => {
          const a = doc.line(d.line);
          const from = Math.min(a.from + d.col - 1, a.to);
          const b = doc.line(Math.min(Math.max(d.endLine, d.line), doc.lines));
          const to = Math.max(Math.min(b.from + d.endCol - 1, b.to), Math.min(from + 1, doc.length));
          return { from, to, severity: 'error', message: d.message };
        });
      view.dispatch(setDiagnostics(view.state, found));
    },
    clearMarks: () => view.dispatch(setDiagnostics(view.state, [])),
  };
}

// Code shown in the lessons, colored like the editor (static classes, see learn.css `.tok-*`).
export function highlight(code) {
  const escape = (x) => x.replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]);
  let html = '';
  let at = 0;
  highlightTree(kova.parser.parse(code), classHighlighter, (from, to, cls) => {
    if (from > at) html += escape(code.slice(at, from));
    html += `<span class="${cls}">${escape(code.slice(from, to))}</span>`;
    at = to;
  });
  return html + escape(code.slice(at));
}
