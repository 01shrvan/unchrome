import type ts from 'typescript';

import { calleeName, type Evaluator } from '../react/evaluate.ts';
import type { Scope } from '../react/scope.ts';
import { literal, literalText, type Value } from '../react/values.ts';

const CLASS_MODULES = new Set(['cn', 'clsx', 'clsx/lite', 'classnames', 'tailwind-merge', 'classcat']);
const TRANSLATION_MODULES = new Set(['react-i18next', 'i18next', 'next-intl']);

export function callLibrary(
  evaluator: Evaluator,
  target: Value,
  inputs: () => Value[],
  node: ts.CallExpression,
  scope: Scope,
): Value | undefined {
  if (target.kind === 'translator') {
    evaluator.translated += 1;
    return translate(inputs());
  }
  if (target.kind === 'variants') return pickVariants(target, inputs()[0]);
  const name = target.kind === 'external' ? target.name.replace(/^(React|default|\*)\./, '') : calleeName(node);

  if (target.kind === 'external') {
    if (CLASS_MODULES.has(target.module)) return { kind: 'classes', items: inputs() };
    if (target.module === 'class-variance-authority') return readVariants(inputs());
    if (TRANSLATION_MODULES.has(target.module) && /^(useTranslations?|getFixedT)$/.test(name)) {
      return { kind: 'translator' };
    }
  }

  switch (name) {
    case 'useMemo': {
      const [callback] = inputs();
      return callback && evaluator.apply(callback, []);
    }
    case 'useCallback':
      return inputs()[0];
    case 'createElement': {
      const [tag, props, ...children] = inputs();
      if (!tag) return undefined;
      const entries = props?.kind === 'object' ? props.entries : new Map<string, Value>();
      return { kind: 'created', tag, props: entries, children, node };
    }
    case 'String':
    case 'Boolean':
      return target.kind === 'data' ? inputs()[0] : undefined;
    case 'from': {
      const [source] = inputs();
      const length = source?.kind === 'object' ? source.entries.get('length') : undefined;
      if (length?.kind !== 'literal') return undefined;
      return { kind: 'array', items: Array.from({ length: Number(length.value) }, () => literal(null)) };
    }
    default:
      if (/^use[A-Z]/.test(name)) return evaluator.unknown(node, scope, hookName(node, name));
      return undefined;
  }
}

function hookName(node: ts.CallExpression, name: string): string {
  const selected = /\.(\w+)(\(\))?\s*\)?$/.exec(node.arguments[0]?.getText() ?? '');
  return selected?.[1] ?? name.replace(/^use/, '');
}

function translate(inputs: Value[]): Value | undefined {
  const [key, second, third] = inputs;
  const text = literalText(second) ?? literalText(key);
  if (text === undefined) return undefined;
  const options = [second, third].find((value) => value?.kind === 'object');
  const entries = options?.kind === 'object' ? options.entries : new Map<string, Value>();
  const parts: Value[] = [];
  let last = 0;
  for (const match of text.matchAll(/\{\{?\s*(\w+)\s*\}?\}/g)) {
    if (match.index > last) parts.push(literal(text.slice(last, match.index)));
    parts.push(entries.get(match[1] ?? '') ?? literal(match[0]));
    last = match.index + match[0].length;
  }
  if (parts.length === 0) return literal(text);
  if (last < text.length) parts.push(literal(text.slice(last)));
  return { kind: 'template', parts };
}

function readVariants(inputs: Value[]): Value {
  const [base = literal(''), options] = inputs;
  const entries = options?.kind === 'object' ? options.entries : new Map<string, Value>();
  const groups = entries.get('variants');
  const defaults = entries.get('defaultVariants');
  return {
    kind: 'variants',
    base,
    groups: groups?.kind === 'object' ? groups.entries : new Map(),
    defaults: defaults?.kind === 'object' ? defaults.entries : new Map(),
  };
}

function pickVariants(
  source: Extract<Value, { kind: 'variants' }>,
  choice: Value | undefined,
): Value {
  const chosen = choice?.kind === 'object' ? choice.entries : new Map<string, Value>();
  const items: Value[] = [source.base];
  for (const [group, options] of source.groups) {
    if (options.kind !== 'object') continue;
    const fallback = source.defaults.get(group);
    const standard = options.entries.get(literalText(fallback) ?? '') ?? literal('');
    const picked = chosen.get(group);
    if (!picked || (picked.kind === 'literal' && picked.value === null)) items.push(standard);
    else if (picked.kind === 'literal') items.push(options.entries.get(String(picked.value)) ?? standard);
    else {
      const arms = [...options.entries].map(([literalName, value]) => ({ literal: literalName, value }));
      items.push({ kind: 'match', subject: picked, arms, otherwise: standard });
    }
  }
  const extra = chosen.get('className') ?? chosen.get('class');
  if (extra) items.push(extra);
  return { kind: 'classes', items };
}
