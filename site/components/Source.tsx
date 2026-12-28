export default function Source({ text, id }: { text: string; id?: string }) {
  const tokens = /"(?:\\.|[^"\\\n])*"|#.*|^[ \t]*[a-z][\w-]*\b|[\w-]+(?=:)|[-.<=>]+>/gm;
  const classes = /^\s*(?:classes|class|interface)\s/m.test(text);
  const parts = [];
  let end = 0;
  let match;
  while ((match = tokens.exec(text))) {
    const value = match[0];
    // Resume after the UML visibility marker so the field and any trailing comment get their own tokens.
    if (classes && /^# \w+\s*(?:[:(\[#]|$)/.test(value)) {
      tokens.lastIndex = match.index + 1;
      continue;
    }
    const type = value.startsWith('#') ? 'comment' : value.startsWith('"') ? 'literal' : 'keyword';
    parts.push(text.slice(end, match.index), <span key={match.index} className={type}>{value}</span>);
    end = match.index + value.length;
  }
  return <code id={id} className="source">{parts}{text.slice(end)}</code>;
}
