import { parseLength } from './length.ts';
import { splitTopLevel } from './text.ts';

export interface Screen {
  width: number;
  height: number;
  mode: 'light' | 'dark';
}

const FIXED: Record<string, string> = {
  hover: 'hover',
  'any-hover': 'hover',
  pointer: 'fine',
  'any-pointer': 'fine',
  'prefers-reduced-motion': 'no-preference',
  'prefers-reduced-transparency': 'no-preference',
  'prefers-contrast': 'no-preference',
  'forced-colors': 'none',
  'inverted-colors': 'none',
  'display-mode': 'browser',
};

export function holds(condition: string, screen: Screen): boolean {
  const space = condition.indexOf(' ');
  const name = condition.slice(0, space);
  const query = condition.slice(space + 1).trim();
  if (name === 'supports') return !query.startsWith('not');
  if (name === 'media') return splitTopLevel(query, ',').some((part) => mediaHolds(part, screen));
  return false;
}

function mediaHolds(query: string, screen: Screen): boolean {
  const negated = /^not\s+/.test(query);
  const parts = query.replace(/^(not|only)\s+/, '').split(/\s+and\s+(?![^(]*\))/);
  const result = parts.every((part) => featureHolds(part.trim(), screen));
  return negated ? !result : result;
}

function featureHolds(part: string, screen: Screen): boolean {
  if (part === 'screen' || part === 'all') return true;
  if (!part.startsWith('(')) return false;
  const inner = part.slice(1, -1).trim();

  const range = /^(width|height)\s*(>=|<=|>|<|=)\s*(.+)$/.exec(inner);
  if (range) return compare(screen[range[1] as 'width' | 'height'], range[2] ?? '=', range[3] ?? '');

  const [feature = '', value = ''] = inner.split(':').map((piece) => piece.trim());
  const bound = /^(min|max)-(width|height)$/.exec(feature);
  if (bound) {
    const actual = screen[bound[2] as 'width' | 'height'];
    return compare(actual, bound[1] === 'min' ? '>=' : '<=', value);
  }
  if (feature === 'prefers-color-scheme') return value === screen.mode;
  const fixed = FIXED[feature];
  if (fixed === undefined) return false;
  return value === '' ? fixed !== 'none' : fixed === value;
}

function compare(actual: number, operator: string, text: string): boolean {
  const length = parseLength(text);
  if (length?.unit !== 'px') return false;
  if (operator === '>=') return actual >= length.value;
  if (operator === '<=') return actual <= length.value;
  if (operator === '>') return actual > length.value;
  if (operator === '<') return actual < length.value;
  return actual === length.value;
}
