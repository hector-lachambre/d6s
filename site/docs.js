const menu = document.querySelector('#menu');
const sections = document.querySelector('#sections');
const finder = document.querySelector('#finder');
const input = finder.querySelector('input');
const results = document.querySelector('#results');
const zoom = document.querySelector('#zoom');
const statusMessage = document.querySelector('#status');

function toggleMenu(open) {
  menu.setAttribute('aria-expanded', String(open));
  sections.classList.toggle('open', open);
  if (open) sections.querySelector('[aria-current]').focus();
}

menu.onclick = () => toggleMenu(!sections.classList.contains('open'));
document.addEventListener('pointerdown', event => {
  if (!menu.contains(event.target) && !sections.contains(event.target)) toggleMenu(false);
});
document.addEventListener('focusin', event => {
  if (!menu.contains(event.target) && !sections.contains(event.target)) toggleMenu(false);
});
const current = sections.querySelector('[aria-current]');
if (current.offsetTop > sections.clientHeight - 80) sections.scrollTop = current.offsetTop - 140;

function search() {
  const query = input.value.toLowerCase().trim();
  const terms = query.split(/\s+/);
  const hits = entries.map(item => {
    const title = [item.label, item.title, item.path].join(' ').toLowerCase();
    const body = item.text.toLowerCase();
    const section = query && item.toc.find(heading => heading.text.toLowerCase().includes(query));
    const score = (section ? 3 : 0) + terms.reduce((n, term) => n + (title.includes(term) ? 5 : body.includes(term) ? 1 : -1000), 0);
    return { item, score, section, start: Math.max(0, body.indexOf(query) - 30) };
  }).filter(hit => hit.score > 0).sort((a, b) => b.score - a.score).slice(0, 10);
  results.replaceChildren();
  finder.querySelector('[role="status"]').textContent = hits.length === 1 ? 'One result' : hits.length + ' results';
  if (!hits.length) results.textContent = 'No results. Try a diagram type, option or command.';
  for (const { item, start, section } of hits) {
    const link = document.createElement('a');
    link.href = results.dataset.base + item.path + '.html' + (section ? '#' + section.id : '');
    const hint = document.createElement('small');
    hint.textContent = query ? item.text.slice(start, start + 135) : item.section;
    link.append(section ? item.label + ' / ' + section.text : item.label, hint);
    results.append(link);
  }
  results.scrollTop = 0;
}

function openSearch() {
  toggleMenu(false);
  finder.showModal();
  input.select();
  search();
}
document.querySelector('#search').onclick = openSearch;
input.oninput = search;
finder.addEventListener('keydown', event => {
  const focused = document.activeElement;
  if (event.key === 'Enter' && focused === input) {
    event.preventDefault();
    results.firstElementChild?.click();
  }
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault();
    const options = [input, ...results.children];
    const next = options.indexOf(focused) + (event.key === 'ArrowUp' ? -1 : 1);
    options[(next + options.length) % options.length].focus();
  }
});
document.addEventListener('keydown', event => {
  if (document.querySelector('dialog[open]')) return;
  if (event.key === '/' || ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k')) {
    event.preventDefault();
    openSearch();
  }
  if (event.key === 'Escape' && sections.classList.contains('open')) {
    toggleMenu(false);
    menu.focus();
  }
});

for (const figure of document.querySelectorAll('figure')) {
  const button = figure.querySelector('.theme');
  button.onclick = () => {
    const light = figure.classList.toggle('light');
    const src = light ? figure.dataset.light : figure.dataset.dark;
    figure.querySelector('img').src = src;
    for (const link of figure.querySelectorAll('.drawing, .svg, .expand')) link.href = src;
    button.textContent = light ? 'Dark theme' : 'Light theme';
  };
}

for (const link of document.querySelectorAll('.drawing, .expand')) {
  link.onclick = event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    preview.src = link.href;
    preview.alt = link.closest('figure').querySelector('img').alt;
    zoom.showModal();
  };
}
const sizeButton = document.querySelector('#size');
const preview = zoom.querySelector('img');
function setSize(actual) {
  preview.classList.toggle('actual', actual);
  sizeButton.textContent = actual ? 'Fit to window' : 'Actual size';
}
sizeButton.onclick = preview.onclick = () => setSize(!preview.classList.contains('actual'));
zoom.onclose = () => setSize(false);
for (const dialog of [zoom, finder]) {
  dialog.onclick = event => {
    if (event.target === dialog) dialog.close();
  };
}

let hideStatus;
for (const code of document.querySelectorAll('code.source')) highlight(code, code.textContent);
for (const button of document.querySelectorAll('[data-copy], [data-icon]')) {
  button.onclick = async () => {
    const icon = button.dataset.icon;
    const source = icon ? 'icon: ' + icon : button.closest('.snippet').querySelector('code').textContent;
    try {
      await navigator.clipboard.writeText(source);
      statusMessage.textContent = icon ? 'Copied ' + source : 'Copied to clipboard';
    } catch {
      window.prompt('Copy this text', source);
      return;
    }
    clearTimeout(hideStatus);
    hideStatus = setTimeout(() => { statusMessage.textContent = ''; }, 1800);
  };
}

const headings = [...document.querySelectorAll('article h2')];
const links = document.querySelectorAll('aside a[href^="#"]');
function updateSection() {
  const bottom = scrollY > 0 && scrollY + innerHeight >= document.documentElement.scrollHeight - 2;
  const selected = bottom ? headings.length - 1 : headings.findLastIndex(heading => heading.getBoundingClientRect().top <= 122);
  links.forEach((link, index) => link.classList.toggle('active', index === selected));
}
updateSection();
window.addEventListener('scroll', updateSection, { passive: true });
