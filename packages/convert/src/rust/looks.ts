import type { Plan } from '../libraries/plan.ts';
import { bare, choose, literal, literalText, negate, NOTHING, type Value } from '../react/values.ts';

export interface Look {
  classes: string[];
  attributes: Record<string, string>;
}

export interface Group {
  subject?: Value;
  alternatives: { test: Value; literal?: string; look: Look }[];
  otherwise: Look;
}

export interface Looks {
  always: Look;
  groups: Group[];
  passed: Value[];
}

export function looksOf(plan: Plan, valuesOf: (attribute: string, classes: string[]) => string[]): Looks {
  const looks: Looks = { always: look([]), groups: [], passed: [] };
  for (const value of plan.classes) merge(looks, fromClasses(value));
  for (const [name, value] of plan.attributes) addAttribute(looks, name, value, valuesOf(name, looks.always.classes));
  return looks;
}

export function join(...parts: Look[]): Look {
  return {
    classes: parts.flatMap((part) => part.classes),
    attributes: Object.assign({}, ...parts.map((part) => part.attributes)) as Record<string, string>,
  };
}

function look(classes: string[], attributes: Record<string, string> = {}): Look {
  return { classes, attributes };
}

function merge(into: Looks, from: Looks): void {
  into.always = join(into.always, from.always);
  into.groups.push(...from.groups);
  into.passed.push(...from.passed);
}

function fromClasses(value: Value): Looks {
  const looks: Looks = { always: look([]), groups: [], passed: [] };
  switch (value.kind) {
    case 'named':
      merge(looks, fromClasses(value.value));
      break;
    case 'literal':
      if (typeof value.value === 'string') looks.always = look(names(value.value));
      break;
    case 'classes':
    case 'array':
    case 'sequence':
      for (const item of value.items) merge(looks, fromClasses(item));
      break;
    case 'template':
      for (const part of value.parts) merge(looks, fromClasses(part));
      break;
    case 'object':
      for (const [name, test] of value.entries) merge(looks, fromClasses(choose(test, literal(name), NOTHING)));
      break;
    case 'and':
      merge(looks, guarded(value.left, fromClasses(value.right)));
      break;
    case 'or':
      merge(looks, fromClasses(value.left));
      break;
    case 'choose': {
      const yes = fromClasses(value.yes);
      const no = fromClasses(value.no);
      looks.groups.push({ alternatives: [{ test: value.test, look: yes.always }], otherwise: no.always });
      merge(looks, guarded(value.test, { ...yes, always: look([]) }));
      merge(looks, guarded(negate(value.test), { ...no, always: look([]) }));
      break;
    }
    case 'match':
      looks.groups.push({
        subject: value.subject,
        alternatives: value.arms.map((arm) => ({
          test: compare(value.subject, arm.literal),
          literal: arm.literal,
          look: fromClasses(arm.value).always,
        })),
        otherwise: fromClasses(value.otherwise).always,
      });
      break;
    case 'data':
      if (value.shape.literals && value.shape.literals.length <= 24) {
        looks.groups.push({
          subject: value,
          alternatives: value.shape.literals.map((text) => ({
            test: compare(value, text),
            literal: text,
            look: look(names(text)),
          })),
          otherwise: look([]),
        });
      } else looks.passed.push(value);
      break;
  }
  return looks;
}

function guarded(test: Value, inner: Looks): Looks {
  const groups: Group[] = [];
  if (inner.always.classes.length > 0) {
    groups.push({ alternatives: [{ test, look: inner.always }], otherwise: look([]) });
  }
  for (const group of inner.groups) {
    groups.push({
      alternatives: [
        ...group.alternatives.map((item) => ({ test: both(test, item.test), look: item.look })),
        { test, look: group.otherwise },
      ],
      otherwise: look([]),
    });
  }
  return { always: look([]), groups, passed: inner.passed };
}

function addAttribute(looks: Looks, name: string, given: Value, styled: string[]): void {
  const value = bare(given);
  if (value.kind === 'literal') {
    if (value.value !== null && value.value !== false) looks.always.attributes[name] = String(value.value);
    return;
  }
  if (value.kind === 'choose') {
    const one = (side: Value) =>
      look([], side.kind === 'literal' && side.value !== null ? { [name]: String(side.value) } : {});
    looks.groups.push({ alternatives: [{ test: value.test, look: one(value.yes) }], otherwise: one(value.no) });
    return;
  }
  if (value.kind !== 'data') return;
  const options = value.shape.literals ?? (name.startsWith('data-') ? styled : []);
  if (options.length === 0 || options.length > 24) return;
  const usual = literalText(value.fallback);
  looks.groups.push({
    subject: value,
    alternatives: options.map((text) => ({
      test: compare(value, text),
      literal: text,
      look: look([], { [name]: text }),
    })),
    otherwise: look([], usual === undefined ? {} : { [name]: usual }),
  });
}

function compare(subject: Value, text: string): Value {
  return { kind: 'compare', operator: '==', left: subject, right: literal(text) };
}

function both(left: Value, right: Value): Value {
  return { kind: 'and', left, right };
}

function names(text: string): string[] {
  return text.split(/\s+/).filter((name) => name !== '');
}
