// The released binary deserializes config.json into these Rust structs. Its schema
// command exposes reply schemas only, so read the file contract from the decoder.
import fs from 'node:fs';

const configSource = '../crates/biomcp/src/config/file.rs';

function fields(source, name) {
  const body = source.match(new RegExp(`struct ${name} \\{\\n([\\s\\S]+?)^\\}`, 'm'))?.[1];
  if (!body) throw new Error(`configuration: missing ${name} in ${configSource}`);
  return body.trim().split('\n').map((line) => {
    const field = line.trim().match(/^(?:pub\(super\) )?(\w+): (.+),$/);
    if (!field) throw new Error(`configuration: cannot parse ${name} field ${line.trim()}`);
    const [, key, type] = field;
    return [key, type.replace(/^Option<(.+)>$/, '$1')];
  });
}

const valueType = (type) => {
  if (type === 'bool') return 'boolean';
  if (/^(String|PathBuf)$/.test(type)) return 'string';
  if (/^(?:u\d+|usize)$/.test(type)) return 'nonnegative integer';
  if (/^std::num::NonZero/.test(type)) return 'positive integer';
  if (type === 'Vec<String>') return 'array of strings';
  if (type.startsWith('BTreeMap<')) return 'object';
  const choices = {
    'crate::grammar::Format': '`"json"`, `"md"`',
    'crate::command::DeclaredUse': '`"restricted"`, `"commercial"`, `"academic"`',
    ToolMode: '`"single"`, `"typed"`',
    McpCatalog: '`"full"`, `"compact"`',
    ReplyForm: '`"once"`, `"both"`, `"structured-only"`, `"text-only"`',
  };
  if (!choices[type]) throw new Error(`configuration: unknown value type ${type}`);
  return choices[type];
};

export function configRows(notes) {
  const source = fs.readFileSync(configSource, 'utf8');
  const settings = fields(source, 'ConfigFile').flatMap(([key, type]) =>
    type === 'Http' ? fields(source, type).map(([child, kind]) => [`${key}.${child}`, kind]) : [[key, type]]);
  const names = new Set(settings.map(([name]) => name));
  for (const name of Object.keys(notes)) {
    if (!names.has(name)) throw new Error(`configuration: notes for unknown setting ${name}`);
  }
  return settings.sort(([a], [b]) => a.localeCompare(b)).map(([name, type]) => {
    if (!notes[name]) throw new Error(`configuration: missing description for ${name}`);
    return `| \`${name}\` | ${valueType(type)} | ${notes[name]} |`;
  });
}
