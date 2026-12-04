const filter = document.querySelector('[data-biodata-filter]');
const input = filter.querySelector('input');
const status = filter.querySelector('[role="status"]');
const list = filter.querySelector('ul');
let index;

async function loadIndex() {
  const reply = await fetch('/biodata/index.json');
  if (!reply.ok) throw new Error('BioData index unavailable');
  return (await reply.json()).flatMap(([family, types]) =>
    types.flatMap(([name, anchor, fields, alias]) => [
      { label: name, name, alias, href: `/biodata/${family}/#${anchor}` },
      ...fields.map(([field, id]) => ({
        label: `${name}.${field}`, name: field.split('.').at(-1), alias: '', href: `/biodata/${family}/#${id}`,
      })),
    ]),
  ).map((entry) => ({
    ...entry, key: entry.name.toLowerCase(), text: `${entry.label} ${entry.alias}`.toLowerCase(),
  }));
}

const limit = 20;
async function update() {
  const query = input.value.trim().toLowerCase();
  list.replaceChildren();
  status.textContent = '';
  if (!query) return;
  try {
    index ??= loadIndex();
    const entries = await index;
    if (query !== input.value.trim().toLowerCase()) return;
    list.replaceChildren();
    const exact = [];
    const partial = [];
    for (const entry of entries) {
      if (entry.key === query) exact.push(entry);
      else if (entry.text.includes(query)) partial.push(entry);
    }
    const count = exact.length + partial.length;
    status.textContent = count === 0 ? 'No matching types or fields.'
      : count > limit ? `Showing ${limit} of ${count} matches. Keep typing to narrow the results.`
        : `${count} ${count === 1 ? 'match' : 'matches'}.`;
    for (const { label, href } of [...exact, ...partial].slice(0, limit)) {
      const item = document.createElement('li');
      const link = document.createElement('a');
      link.href = href;
      link.textContent = label;
      item.append(link);
      list.append(item);
    }
  } catch {
    index = undefined;
    if (query === input.value.trim().toLowerCase()) {
      status.textContent = 'The BioData filter could not load. Type again to retry.';
    }
  }
}

input.addEventListener('input', update);
filter.hidden = false;
