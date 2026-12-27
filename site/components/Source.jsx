export default function Source({ text, id }) {
  const tokens = /"[^"\n]*"|^\s*[a-z][\w-]*\b|[\w-]+(?=:)|[-.<=>]+>/gm;
  const parts = [];
  let end = 0;
  for (const match of text.matchAll(tokens)) {
    const value = match[0];
    const type = value.startsWith('"') ? 'literal' : 'keyword';
    parts.push(text.slice(end, match.index), <span key={match.index} className={type}>{value}</span>);
    end = match.index + value.length;
  }
  return <code id={id} className="source">{parts}{text.slice(end)}</code>;
}
