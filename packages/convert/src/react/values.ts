import type ts from 'typescript';

import type { Scope } from './scope.ts';

export type ShapeKind =
  | 'text'
  | 'number'
  | 'flag'
  | 'action'
  | 'element'
  | 'icon'
  | 'list'
  | 'object'
  | 'unknown';

export interface Shape {
  kind: ShapeKind;
  literals?: string[] | undefined;
  optional?: boolean | undefined;
  of?: ShapeKind | undefined;
}

export type Root =
  | { kind: 'prop'; name: string }
  | { kind: 'item'; name: string; id: number }
  | { kind: 'computed'; name: string; source: string; typeOf?: Value };

export interface Data {
  kind: 'data';
  root: Root;
  path: string[];
  shape: Shape;
  inputs: Data[];
  fallback?: Value | undefined;
}

export interface ComponentSource {
  name: string;
  declaration: ts.FunctionDeclaration | ts.ArrowFunction | ts.FunctionExpression;
  file: ts.SourceFile;
}

export type Value =
  | Data
  | { kind: 'literal'; value: string | number | boolean | null }
  | { kind: 'named'; name: string; value: Value }
  | { kind: 'not'; value: Value }
  | { kind: 'and' | 'or'; left: Value; right: Value }
  | { kind: 'compare'; operator: string; left: Value; right: Value }
  | { kind: 'choose'; test: Value; yes: Value; no: Value }
  | { kind: 'match'; subject: Value; arms: { literal: string; value: Value }[]; otherwise: Value }
  | { kind: 'template'; parts: Value[] }
  | { kind: 'object'; entries: Map<string, Value> }
  | { kind: 'array'; items: Value[] }
  | { kind: 'sequence'; items: Value[] }
  | { kind: 'rest'; of: Value }
  | { kind: 'classes'; items: Value[] }
  | { kind: 'jsx'; node: ts.JsxElement | ts.JsxSelfClosingElement; scope: Scope }
  | { kind: 'created'; tag: Value; props: Map<string, Value>; children: Value[]; node: ts.Node }
  | { kind: 'list'; source: Data; id: number; body: Value; node: ts.Node }
  | { kind: 'index'; id: number }
  | { kind: 'function'; name?: string | undefined; node: ts.FunctionLikeDeclaration; scope: Scope }
  | { kind: 'component'; component: ComponentSource }
  | { kind: 'external'; module: string; name: string }
  | { kind: 'translator' }
  | { kind: 'variants'; base: Value; groups: Map<string, Value>; defaults: Map<string, Value> };

export const NOTHING: Value = { kind: 'literal', value: null };

export function bare(value: Value): Value {
  return value.kind === 'named' ? bare(value.value) : value;
}

export function literal(value: string | number | boolean | null): Value {
  return { kind: 'literal', value };
}

export function isNothing(value: Value): boolean {
  return value.kind === 'literal' && (value.value === null || value.value === false);
}

export function literalText(value: Value | undefined): string | undefined {
  if (value?.kind !== 'literal' || value.value === null) return undefined;
  return String(value.value);
}

export function keyOf(data: Data): string {
  const root = data.root;
  const start =
    root.kind === 'computed'
      ? `${root.source}(${data.inputs.map(keyOf).join()})`
      : `${root.kind}:${root.kind === 'item' ? root.id : root.name}`;
  return [start, ...data.path].join('.');
}

export function sourceOf(data: Data): string {
  const start = data.root.kind === 'computed' ? data.root.source : data.root.name;
  return [start, ...data.path].join('.');
}

export function negate(value: Value): Value {
  if (value.kind === 'not') return value.value;
  if (value.kind === 'literal') return literal(!value.value);
  return { kind: 'not', value };
}

export function choose(test: Value, yes: Value, no: Value): Value {
  if (test.kind === 'literal') return test.value ? yes : no;
  return { kind: 'choose', test, yes, no };
}

export function knownAs(value: Value): boolean | undefined {
  const inner = bare(value);
  switch (inner.kind) {
    case 'literal':
      return Boolean(inner.value);
    case 'not': {
      const known = knownAs(inner.value);
      return known === undefined ? undefined : !known;
    }
    case 'and':
    case 'or': {
      const sides = [knownAs(inner.left), knownAs(inner.right)];
      const decides = inner.kind === 'or';
      if (sides.includes(decides)) return decides;
      return sides.includes(undefined) ? undefined : !decides;
    }
    case 'compare': {
      const [left, right] = [bare(inner.left), bare(inner.right)];
      if (left.kind !== 'literal' || right.kind !== 'literal') return undefined;
      if (inner.operator === '==') return left.value === right.value;
      return inner.operator === '!=' ? left.value !== right.value : undefined;
    }
    default:
      return undefined;
  }
}

export function member(value: Value, key: string, shape: Shape): Value {
  switch (value.kind) {
    case 'data':
      return { ...value, path: [...value.path, key], shape, fallback: undefined };
    case 'rest':
      return member(value.of, key, shape);
    case 'object':
      return value.entries.get(key) ?? NOTHING;
    case 'array':
      if (key === 'length') return literal(value.items.length);
      return value.items[Number(key)] ?? NOTHING;
    case 'choose':
      return choose(value.test, member(value.yes, key, shape), member(value.no, key, shape));
    case 'match':
      return {
        ...value,
        arms: value.arms.map((arm) => ({ ...arm, value: member(arm.value, key, shape) })),
        otherwise: member(value.otherwise, key, shape),
      };
    case 'external':
      return { ...value, name: `${value.name}.${key}` };
    case 'translator':
      return value;
    case 'named':
      return member(value.value, key, shape);
    default:
      return NOTHING;
  }
}

export function leaves(value: Value): Data[] {
  switch (value.kind) {
    case 'data':
      return [value];
    case 'not':
    case 'named':
      return leaves(value.value);
    case 'and':
    case 'or':
    case 'compare':
      return [...leaves(value.left), ...leaves(value.right)];
    case 'choose':
      return [value.test, value.yes, value.no].flatMap(leaves);
    case 'match':
      return [value.subject, ...value.arms.map((arm) => arm.value), value.otherwise].flatMap(leaves);
    case 'template':
      return value.parts.flatMap(leaves);
    case 'object':
      return [...value.entries.values()].flatMap(leaves);
    case 'array':
    case 'sequence':
    case 'classes':
      return value.items.flatMap(leaves);
    case 'rest':
      return leaves(value.of);
    case 'list':
      return leaves(value.source);
    default:
      return [];
  }
}

export function typeName(value: Value): string | undefined {
  const inner = bare(value);
  switch (inner.kind) {
    case 'literal':
      return inner.value === null ? 'undefined' : typeof inner.value;
    case 'template':
      return 'string';
    case 'jsx':
    case 'created':
    case 'sequence':
      return 'object';
    case 'choose': {
      const yes = typeName(inner.yes);
      return yes === typeName(inner.no) ? yes : undefined;
    }
    case 'data':
      return inner.shape.kind === 'text' ? 'string' : undefined;
    default:
      return undefined;
  }
}

export function usesIndex(value: Value): boolean {
  switch (value.kind) {
    case 'index':
      return true;
    case 'named':
    case 'not':
      return usesIndex(value.value);
    case 'and':
    case 'or':
    case 'compare':
      return usesIndex(value.left) || usesIndex(value.right);
    case 'choose':
      return [value.test, value.yes, value.no].some(usesIndex);
    case 'template':
      return value.parts.some(usesIndex);
    default:
      return false;
  }
}

export function substitute(value: Value, replace: (root: Root) => Value | undefined): Value {
  const again = (inner: Value) => substitute(inner, replace);
  switch (value.kind) {
    case 'data': {
      const replacement = replace(value.root);
      if (replacement) {
        return value.path.reduce<Value>(
          (current, key, index) =>
            member(current, key, index === value.path.length - 1 ? value.shape : { kind: 'object' }),
          replacement,
        );
      }
      if (value.root.kind === 'computed' && value.root.typeOf) {
        const inner = again(value.root.typeOf);
        const name = typeName(inner);
        return name ? literal(name) : { ...value, root: { ...value.root, typeOf: inner }, inputs: leaves(inner) };
      }
      return { ...value, inputs: value.inputs.flatMap((input) => leaves(again(input))) };
    }
    case 'named':
      return { ...value, value: again(value.value) };
    case 'not':
      return negate(again(value.value));
    case 'and':
    case 'or':
    case 'compare':
      return { ...value, left: again(value.left), right: again(value.right) };
    case 'choose':
      return choose(again(value.test), again(value.yes), again(value.no));
    case 'template':
      return { kind: 'template', parts: value.parts.map(again) };
    default:
      return value;
  }
}
