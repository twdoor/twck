const root = document.documentElement;
const theme = document.querySelector('#theme');
const menu = document.querySelector('#menu');
const sidebar = document.querySelector('#sidebar');
const search = document.querySelector('#search');
const finder = document.querySelector('#finder');
const query = document.querySelector('#query');
const results = document.querySelector('#results');

theme.hidden = menu.hidden = search.hidden = false;
theme.setAttribute('aria-pressed', root.dataset.theme === 'dark');
theme.addEventListener('click', () => {
  const dark = root.dataset.theme !== 'dark';
  root.dataset.theme = dark ? 'dark' : 'light';
  theme.setAttribute('aria-pressed', dark);
  try { localStorage.setItem('twck-theme', root.dataset.theme); } catch {}
});

function setMenu(open) {
  menu.setAttribute('aria-expanded', open);
  sidebar.classList.toggle('open', open);
  if (open) sidebar.querySelector('[aria-current]').focus();
}

menu.addEventListener('click', () => setMenu(!sidebar.classList.contains('open')));
function closeOutsideMenu(event) {
  if (sidebar.classList.contains('open') && !menu.contains(event.target) && !sidebar.contains(event.target)) {
    setMenu(false);
  }
}
document.addEventListener('click', closeOutsideMenu);
document.addEventListener('focusin', closeOutsideMenu);

for (const code of document.querySelectorAll('pre code')) {
  const button = document.createElement('button');
  button.className = 'copy';
  button.innerHTML = '<svg aria-hidden="true"><use href="assets/icons.svg#copy"/></svg>';
  function label(text) {
    button.title = text;
    button.setAttribute('aria-label', text);
  }
  label('Copy code');
  code.after(button);
  button.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(code.textContent.trimEnd());
      button.classList.add('done');
      button.querySelector('use').setAttribute('href', 'assets/icons.svg#check');
      label('Copied');
    } catch {
      window.getSelection().selectAllChildren(code);
      label('Text selected. Copy with Ctrl+C');
    }
    setTimeout(() => {
      button.classList.remove('done');
      button.querySelector('use').setAttribute('href', 'assets/icons.svg#copy');
      label('Copy code');
    }, 2000);
  });
}

function link(href, title) {
  const anchor = document.createElement('a');
  anchor.href = href;
  anchor.textContent = title;
  return anchor;
}

const outline = document.querySelector('#outline');
const headings = [...document.querySelectorAll('article h2[id]')];
if (headings.length > 1) {
  const anchors = headings.map(heading => link('#' + heading.id, heading.textContent));
  outline.append(...anchors);
  outline.hidden = false;
  function showSection() {
    const bottom = window.scrollY > 0 && window.scrollY + innerHeight >= root.scrollHeight - 1;
    const index = bottom ? headings.length - 1 : headings.findLastIndex(h => h.getBoundingClientRect().top <= 120);
    anchors.forEach((anchor, i) => {
      if (i === Math.max(index, 0)) anchor.setAttribute('aria-current', 'location');
      else anchor.removeAttribute('aria-current');
    });
  }
  showSection();
  window.addEventListener('scroll', showSection);
}

// The index is generated from the same Markdown as the guides and fetched on first use.
let entries;
function indexGuide(guide) {
  const doc = new DOMParser().parseFromString(guide.content, 'text/html');
  const sections = [{ title: guide.title, url: guide.url, text: guide.description }];
  for (const element of doc.body.children) {
    if (element.matches('h2[id]')) {
      sections.push({ title: element.textContent, guide: guide.title, url: guide.url + '#' + element.id, text: '' });
    } else {
      sections.at(-1).text += ' ' + element.textContent;
    }
  }
  return sections;
}

function renderResults() {
  if (!entries) return;
  const term = query.value.toLowerCase().trim();
  const words = term.split(/\s+/);
  const matches = [];
  for (const entry of entries) {
    if (!term && entry.guide) continue;
    const title = entry.title.toLowerCase();
    const text = [title, entry.guide, entry.text].join(' ').toLowerCase();
    if (!words.every(word => text.includes(word))) continue;
    const rank = title === term ? 3 : title.includes(term) ? 2 : text.includes(term) ? 1 : 0;
    matches.push({ entry, rank });
  }
  matches.sort((a, b) => b.rank - a.rank);
  results.replaceChildren();
  for (const { entry } of matches.slice(0, 12)) {
    const item = link(entry.url, entry.title);
    if (entry.guide) {
      const group = document.createElement('small');
      group.textContent = entry.guide;
      item.prepend(group);
    }
    results.append(item);
  }
  if (!matches.length) results.innerHTML = '<p>No matching guides. Try another search.</p>';
  results.scrollTop = 0;
}

async function openSearch() {
  setMenu(false);
  query.value = '';
  finder.showModal();
  query.focus();
  if (!entries) {
    results.innerHTML = '<p>Loading guides…</p>';
    try {
      const response = await fetch('search.json');
      if (!response.ok) throw new Error();
      entries = (await response.json()).flatMap(indexGuide);
    } catch {
      results.innerHTML = '<p>Couldn’t load search. Check your connection and reopen search to retry.</p>';
      return;
    }
  }
  renderResults();
}

search.addEventListener('click', openSearch);
query.addEventListener('input', renderResults);
finder.addEventListener('click', event => {
  if (event.target === finder || event.target.closest('a')) finder.close();
});
document.addEventListener('keydown', event => {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault();
    if (!finder.open) openSearch();
  } else if (finder.open && event.key === 'Escape') {
    event.preventDefault();
    finder.close();
  } else if (finder.open && event.key === 'Enter' && event.target === query) {
    event.preventDefault();
    results.querySelector('a')?.click();
  } else if (finder.open && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
    event.preventDefault();
    const items = [query, ...results.querySelectorAll('a')];
    const index = items.indexOf(document.activeElement);
    const step = event.key === 'ArrowDown' ? 1 : -1;
    items[(index + step + items.length) % items.length].focus();
  } else if (event.key === 'Escape' && sidebar.classList.contains('open')) {
    setMenu(false);
    menu.focus();
  }
});
