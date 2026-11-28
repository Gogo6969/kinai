// Helpers for the spelling underlines of a message box (SpellLayer.svelte).
import type { Misspelling } from '$lib/api';

/** Move the known wrong words along with an edit, so their underlines stay
 *  under the right letters until the checker has seen the new text. Words
 *  the edit touched are dropped — the checker decides about those afresh. */
export function rebase(found: Misspelling[], before: string, after: string): Misspelling[] {
  if (found.length === 0 || before === after) return found;
  const max = Math.min(before.length, after.length);
  let head = 0;
  while (head < max && before.charCodeAt(head) === after.charCodeAt(head)) head++;
  let tail = 0;
  while (
    tail < max - head &&
    before.charCodeAt(before.length - 1 - tail) === after.charCodeAt(after.length - 1 - tail)
  ) {
    tail++;
  }
  const editEnd = before.length - tail; // in `before`
  const shift = after.length - before.length;
  const out: Misspelling[] = [];
  for (const m of found) {
    const end = m.start + m.len;
    if (end < head) out.push(m);
    else if (m.start > editEnd) out.push({ ...m, start: m.start + shift });
    // else: the edit touched or adjoined the word
  }
  return out;
}

// Words the writer closed the popup on. Kept on this device so a name that
// the computer's checker does not know is not underlined again tomorrow.
const KEY = 'kinai.spell.ignored';
const CAP = 500;
let ignored: Set<string> | null = null;

function load(): Set<string> {
  if (ignored) return ignored;
  ignored = new Set();
  try {
    const raw = localStorage.getItem(KEY);
    const list = raw ? JSON.parse(raw) : [];
    if (Array.isArray(list)) for (const w of list) if (typeof w === 'string') ignored.add(w);
  } catch {
    // no storage: the list lives for this session only
  }
  return ignored;
}

export function isIgnored(word: string): boolean {
  return load().has(word.toLowerCase());
}

export function ignoreWord(word: string) {
  const set = load();
  set.add(word.toLowerCase());
  try {
    localStorage.setItem(KEY, JSON.stringify([...set].slice(-CAP)));
  } catch {
    // see load()
  }
}
