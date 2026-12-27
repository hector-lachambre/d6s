// Preserve whitespace and the exact source when copying from the highlighted view.
function highlight(code, text) {
  const tokens = /"[^"\n]*"|^\s*[a-z][\w-]*\b|[\w-]+(?=:)|[-.<=>]+>/gm;
  const fragment = document.createDocumentFragment();
  let end = 0;
  for (const match of text.matchAll(tokens)) {
    const token = document.createElement('span');
    token.className = match[0].startsWith('"') ? 'literal' : 'keyword';
    token.textContent = match[0];
    fragment.append(text.slice(end, match.index), token);
    end = match.index + match[0].length;
  }
  fragment.append(text.slice(end));
  code.replaceChildren(fragment);
}
