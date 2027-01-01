import type ts from 'typescript';

import { literal, type Value } from '../react/values.ts';

export interface Plan {
  tag: string;
  classes: Value[];
  attributes: Map<string, Value>;
  inline: Record<string, string>;
  children: Value[];
  events: Map<string, Value>;
  tooltip?: Value | undefined;
  icon?: Value | undefined;
  image?: Value | undefined;
  size?: Value | undefined;
  spread?: Value | undefined;
}

export interface Use {
  name: string;
  props: Map<string, Value>;
  children: Value[];
  node: ts.Node;
  className: (prefix: string) => string | undefined;
  call: (target: Value, inputs: Value[]) => Value | undefined;
  skip: (what: string) => void;
}

export type Adapted =
  | { kind: 'plan'; plan: Plan }
  | { kind: 'values'; items: Value[] }
  | { kind: 'tooltip'; text: Value; child: Value };

export type Adapter = (use: Use) => Adapted | undefined;

const EVENTS = new Set(['onClick', 'onContextMenu']);

export function plan(tag: string, use: Use, extra: Partial<Plan> = {}): Adapted {
  const attributes = new Map<string, Value>();
  const events = new Map<string, Value>();
  for (const [name, value] of use.props) {
    if (EVENTS.has(name)) events.set(name, value);
    else if (/^(data-|aria-)|^(disabled|type|role|href|open)$/.test(name)) attributes.set(name, value);
  }
  for (const [name, value] of extra.attributes ?? []) attributes.set(name, value);
  const own = use.props.get('className') ?? use.props.get('class');
  const title = use.props.get('title');
  return {
    kind: 'plan',
    plan: {
      tag,
      children: use.children,
      tooltip: title,
      spread: use.props.get('...'),
      ...extra,
      inline: { ...inlineStyle(use.props.get('style')), ...extra.inline },
      attributes,
      events,
      classes: [...(extra.classes ?? []), ...(own ? [own] : [])],
    },
  };
}

export function created(
  tag: string,
  classes: (string | undefined)[],
  children: Value[],
  node: ts.Node,
  more: [string, Value][] = [],
): Value {
  const names = classes.filter((name) => name !== undefined).join(' ');
  return {
    kind: 'created',
    tag: literal(tag),
    props: new Map<string, Value>([['className', literal(names)], ...more]),
    children,
    node,
  };
}

const UNITLESS = new Set(['opacity', 'flex', 'flex-grow', 'flex-shrink', 'font-weight', 'line-height', 'z-index', 'order']);

function inlineStyle(value: Value | undefined): Record<string, string> {
  const result: Record<string, string> = {};
  if (value?.kind !== 'object') return result;
  for (const [name, entry] of value.entries) {
    if (entry.kind !== 'literal' || entry.value === null) continue;
    const property = name.startsWith('--') ? name : name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
    const isPixels = typeof entry.value === 'number' && entry.value !== 0 && !UNITLESS.has(property);
    result[property] = `${entry.value}${isPixels ? 'px' : ''}`;
  }
  return result;
}
