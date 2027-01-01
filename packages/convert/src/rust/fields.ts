import { type Data, keyOf, literalText, sourceOf } from '../react/values.ts';
import { decimal, quoted, snakeCase } from './names.ts';

export type Want = 'text' | 'number' | 'flag' | 'action' | 'element' | 'icon' | 'style' | 'list';

export interface ItemType {
  name: string;
  module: string;
  plain?: string | undefined;
  fields: Field[];
}

export interface Field {
  id: number;
  name: string;
  data: Data;
  wants: Set<Want>;
  item?: ItemType | undefined;
  owner: Owner;
  lengthOf?: Field | undefined;
}

export interface Owner {
  depth: number;
  itemId?: number;
  variable: string;
  index: string;
  usesIndex: boolean;
  fields: Field[];
}

export function typeOf(field: Field): Want {
  const { wants, data } = field;
  for (const kind of ['list', 'element', 'icon', 'action'] as const) {
    if (wants.has(kind)) return kind;
  }
  if (wants.has('style') && wants.size === 1) return 'style';
  const { kind } = data.shape;
  if (kind === 'text' || kind === 'number' || kind === 'flag') return kind;
  if (wants.has('text')) return 'text';
  return wants.has('number') ? 'number' : 'flag';
}

export function rustType(field: Field): string {
  switch (typeOf(field)) {
    case 'text':
    case 'icon':
      return 'SharedString';
    case 'number':
      return 'f32';
    case 'flag':
      return 'bool';
    case 'action':
      return 'Action';
    case 'element':
      return 'Option<AnyElement>';
    case 'style':
      return 'StyleRefinement';
    case 'list':
      if (!field.item && field.data.shape.of === 'element') return 'Vec<AnyElement>';
      return `Vec<${field.item?.plain ?? field.item?.name ?? 'SharedString'}>`;
  }
}

export function useListLengths(owner: Owner): Field[] {
  const lengths = owner.fields.filter((field) => {
    if (field.data.path.at(-1) !== 'length') return false;
    const list = { ...field.data, path: field.data.path.slice(0, -1) };
    field.lengthOf = owner.fields.find((other) => typeOf(other) === 'list' && sameData(other, list));
    return field.lengthOf !== undefined;
  });
  owner.fields = owner.fields.filter((field) => !lengths.includes(field));
  return lengths;
}

export function describe(field: Field): string {
  return sourceOf(field.data);
}

export function defaultOf(field: Field): string | undefined {
  const fallback = field.data.fallback;
  if (fallback?.kind !== 'literal' || fallback.value === null) return undefined;
  const text = literalText(fallback) ?? '';
  switch (typeOf(field)) {
    case 'text':
      return text === '' ? undefined : `${quoted(text)}.into()`;
    case 'number':
      return Number(text) === 0 ? undefined : decimal(Number(text));
    case 'flag':
      return text === 'true' ? 'true' : undefined;
    default:
      return undefined;
  }
}

export function nameFields(fields: Field[], taken: string[] = []): void {
  const candidates = fields.map((field) => {
    const root = field.data.root.name;
    const path = [root, ...field.data.path];
    const needsOwner = path.length > 1 && path.at(-1) === 'length';
    return { field, path, size: needsOwner ? 2 : 1 };
  });
  const nameOf = (entry: (typeof candidates)[number]) => {
    const name = snakeCase(entry.path.slice(-entry.size).join('_'));
    const isPresence = typeOf(entry.field) === 'flag' && entry.field.data.shape.kind === 'object';
    return isPresence && !/^(is|has)_/.test(name) ? `has_${name}` : name;
  };
  for (let round = 0; round < 4; round += 1) {
    for (const entry of candidates) {
      const name = nameOf(entry);
      const clashes = candidates.filter((other) => nameOf(other) === name);
      if (clashes.length > 1) {
        for (const clash of clashes) clash.size = Math.min(clash.size + 1, clash.path.length);
      }
    }
  }
  const used = new Set(taken);
  for (const entry of candidates) {
    const wanted = nameOf(entry);
    let name = wanted;
    if (used.has(name) && typeOf(entry.field) === 'text') name = `${wanted}_text`;
    for (let number = 2; used.has(name); number += 1) name = `${wanted}_${number}`;
    used.add(name);
    entry.field.name = name;
  }
}

export function sameData(field: Field, data: Data): boolean {
  return keyOf(field.data) === keyOf(data);
}
