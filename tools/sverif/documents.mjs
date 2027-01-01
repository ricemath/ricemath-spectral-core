// Deterministic prose checks. Technical notation and quoted source data stay intact.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

export function permittedNames(root) {
  const works = readFileSync(resolve(root, 'docs/bibliography/works.toml'), 'utf8');
  const holder = readFileSync(resolve(root, 'LICENSE-MIT'), 'utf8').match(/Copyright[^\n]+/)[0];
  return new Set((holder + '\n' + [...works.matchAll(/^authors = (.+)$/gm)].map((m) => m[1]).join('\n'))
    .match(/[A-Z][a-z]+/g));
}

export function proseFaults(path, source, permitted = new Set()) {
  const faults = [];
  const text = source.replace(/```[^\n]*\n[\s\S]*?```|~~~[^\n]*\n[\s\S]*?~~~/g, '')
    .replace(/`[^`\n]+`/g, 'notation').replace(/\[([^\]]+)\]\([^)]*\)/g, '$1');
  for (const match of text.matchAll(/\b(?:utili[sz]e|facilitate|aforementioned|henceforth|in order to)\b/gi)) {
    faults.push(`${path}: use simple words: ${match[0]}`);
  }
  // Attribution contexts distinguish people from technical names and headings.
  for (const match of text.matchAll(/\b(?:written by|author(?:s)?\s*:|maintainer\s*:|developed by)\s+([A-Z][\w.]*(?:[ ,]+[A-Z][\w.]*)*)/gim)) {
    const names = match[1].match(/[A-Z][a-z]+/g) ?? [];
    if (names.some((name) => !permitted.has(name))) faults.push(`${path}: unpermitted person: ${match[1]}`);
  }
  for (const match of text.matchAll(/\b[A-Z][a-z]+(?:['’]s)\b/g)) {
    const name = match[0].slice(0, -2);
    if (!permitted.has(name)) faults.push(`${path}: unpermitted person: ${name}`);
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
