// Deterministic prose checks. Technical notation and quoted source data stay intact.
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';

export function permittedNames(root) {
  const folder = resolve(root, 'docs/bibliography/works.d');
  const works = readdirSync(folder).filter((name) => name.endsWith('.toml')).map((name) => readFileSync(resolve(folder, name), 'utf8')).join('\n');
  const holder = readFileSync(resolve(root, 'LICENSE-MIT'), 'utf8').match(/Copyright[^\n]+/)[0];
  const names = [...works.matchAll(/^authors = (.+)$/gm)].flatMap((match) => JSON.parse(match[1]));
  names.push(holder.replace(/^Copyright \(c\) \d+ /, ''));
  return new Set(names.map((name) => name.replace(/[.,]/g, '').toLowerCase().trim()));
}

export function proseFaults(path, source, permitted = new Set()) {
  const faults = [];
  const text = source.replace(/```[^\n]*\n[\s\S]*?```|~~~[^\n]*\n[\s\S]*?~~~/g, '')
    .replace(/`[^`\n]+`/g, 'notation').replace(/\[([^\]]+)\]\([^)]*\)/g, '$1');
  for (const match of text.matchAll(/\b(?:utili[sz]e|facilitate|aforementioned|henceforth|in order to)\b/gi)) {
    faults.push(`${path}: use simple words: ${match[0]}`);
  }
  // Attribution contexts distinguish people from technical names and headings.
  for (const match of text.matchAll(/(?:\bwritten by|\bdeveloped by|^[ \t]*(?:authors?|maintainer)[ \t]*:)[ \t]+([^\n]+)/gim)) {
    const name = match[1].replace(/[.,]/g, '').toLowerCase().trim();
    if (/^notation(?:[ .,]|$)/.test(name)) continue;
    if (!permitted.has(name)) faults.push(`${path}: unpermitted person: ${match[1]}`);
  }
  // A sentence is prose ending in a full stop. Tables, headings, lists of
  // symbols and work packet fields are structured data, not prose sentences.
  const paragraphs = text.split(/\n\s*\n/).filter((part) => !/^\s*(?:[|#>]|KEY_|TITLE:|SIZE:|DEPENDS_ON:|TEXT:|CRITERIA:|\*\*Languages:)/.test(part));
  for (const part of paragraphs) {
    for (const sentence of part.split(/(?<=[.!?])\s+/)) {
      const words = sentence.match(/\b[A-Za-z]+(?:['’-][A-Za-z]+)*\b/g) ?? [];
      if (/[.!?]$/.test(sentence.trim()) && words.length > 35) {
        faults.push(`${path}: split this ${words.length}-word sentence: ${sentence.replace(/\s+/g, ' ').slice(0, 180)}`);
      }
    }
  }
  return faults;
}
