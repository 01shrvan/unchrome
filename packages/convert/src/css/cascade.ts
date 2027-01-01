import { parseColor, sameColor } from './color.ts';
import { holds, type Screen } from './conditions.ts';
import { matches, type Interaction, type StyledElement } from './selector.ts';
import { expand } from './shorthand.ts';
import type { StyleRule, Stylesheet } from './stylesheet.ts';
import { replaceCalls, splitTopLevel } from './text.ts';

export interface StyleValue {
  value: string;
  token: string | undefined;
}

export type Style = Map<string, StyleValue>;

export interface Theme {
  name: string;
  mode: 'light' | 'dark';
  classes: string[];
  attributes: Record<string, string>;
}

export interface Computed {
  style: Style;
  custom: Map<string, string>;
  hoveredAncestors: StyledElement[];
}

const NONE: ReadonlySet<string> = new Set();
export const AT_REST: Interaction = { self: NONE, ancestors: NONE };
const RESETS = new Set(['initial', 'unset', 'revert', 'revert-layer', 'inherit']);

export class Cascade {
  readonly stylesheet: Stylesheet;
  readonly theme: Theme;
  readonly body: StyledElement;
  private readonly outside: StyledElement;
  private readonly screen: Screen;
  private readonly conditions = new Map<string, boolean>();
  private readonly memory = new WeakMap<StyledElement, Map<string, Computed>>();

  constructor(
    stylesheet: Stylesheet,
    theme: Theme,
    size: { width: number; height: number },
    outside: StyledElement,
  ) {
    this.stylesheet = stylesheet;
    this.theme = theme;
    this.screen = { ...size, mode: theme.mode };
    const html = { tag: 'html', classes: theme.classes, attributes: theme.attributes };
    this.body = { tag: 'body', classes: [], attributes: {}, parent: html };
    this.outside = outside;
  }

  compute(element: StyledElement, interaction: Interaction = AT_REST): Computed {
    this.outside.parent = this.body;
    const key = `${[...interaction.self]}|${[...interaction.ancestors]}`;
    let known = this.memory.get(element);
    if (!known) {
      known = new Map();
      this.memory.set(element, known);
    }
    const existing = known.get(key);
    if (existing) return existing;
    const computed = this.calculate(element, interaction);
    known.set(key, computed);
    return computed;
  }

  inherited(element: StyledElement | undefined, property: string): StyleValue | undefined {
    this.outside.parent = this.body;
    for (let current = element; current; current = current.parent) {
      if (current.outside) continue;
      const found = this.compute(current).style.get(property);
      if (found) return found;
    }
    return undefined;
  }

  resolve(text: string, element: StyledElement): string | undefined {
    return this.substitute(text, element, this.compute(element).custom, 0);
  }

  private calculate(element: StyledElement, interaction: Interaction): Computed {
    const custom = new Map<string, string>();
    const style: Style = new Map();
    const hoveredAncestors: StyledElement[] = [];
    if (element.outside) return { style, custom, hoveredAncestors };

    const found = this.matching(element, interaction, hoveredAncestors);
    for (const { property, value } of found) {
      if (property.startsWith('--')) custom.set(property, value.trim());
    }
    for (const { property, value } of found) {
      if (property.startsWith('--')) continue;
      const resolved = this.substitute(value, element, custom, 0);
      if (resolved === undefined) continue;
      for (const [name, part] of expand(property, resolved)) {
        if (RESETS.has(part)) style.delete(name);
        else style.set(name, { value: part, token: this.tokenFor(part, value, element, custom) });
      }
    }
    return { style, custom, hoveredAncestors };
  }

  private matching(
    element: StyledElement,
    interaction: Interaction,
    hoveredAncestors: StyledElement[],
  ): { property: string; value: string }[] {
    const rows: { rule: StyleRule; property: string; value: string; important: boolean }[] = [];
    for (const rule of this.stylesheet.candidates(element.tag, element.classes)) {
      const note = (ancestor: StyledElement) => {
        if (!hoveredAncestors.includes(ancestor)) hoveredAncestors.push(ancestor);
      };
      if (!matches(rule.selector, element, interaction, note)) continue;
      if (!rule.conditions.every((condition) => this.conditionHolds(condition))) continue;
      for (const declaration of rule.declarations) rows.push({ rule, ...declaration });
    }
    rows.sort((left, right) => {
      if (left.important !== right.important) return left.important ? 1 : -1;
      const direction = left.important ? -1 : 1;
      const layers =
        this.stylesheet.layerRank(left.rule.layer) - this.stylesheet.layerRank(right.rule.layer);
      return (
        direction * layers ||
        left.rule.specificity - right.rule.specificity ||
        left.rule.order - right.rule.order
      );
    });
    const inline = Object.entries(element.inline ?? {}).map(([property, value]) => ({
      property,
      value,
    }));
    return [...rows, ...inline];
  }

  private conditionHolds(condition: string): boolean {
    let known = this.conditions.get(condition);
    if (known === undefined) {
      known = holds(condition, this.screen);
      this.conditions.set(condition, known);
    }
    return known;
  }

  private substitute(
    text: string,
    element: StyledElement,
    custom: Map<string, string>,
    depth: number,
  ): string | undefined {
    if (depth > 20) return undefined;
    const filled = replaceCalls(text, 'var', (body) => {
      const comma = body.indexOf(',');
      const name = (comma < 0 ? body : body.slice(0, comma)).trim();
      const fallback = comma < 0 ? undefined : body.slice(comma + 1).trim();
      const value = this.variable(name, element, custom, depth);
      if (value !== undefined) return value;
      return fallback === undefined
        ? undefined
        : this.substitute(fallback, element, custom, depth + 1);
    });
    if (filled === undefined) return undefined;
    return replaceCalls(filled, 'light-dark', (body) => {
      const [light, dark] = splitTopLevel(body, ',');
      return this.theme.mode === 'light' ? light : dark;
    });
  }

  private variable(
    name: string,
    element: StyledElement,
    custom: Map<string, string>,
    depth: number,
  ): string | undefined {
    const own = custom.get(name);
    if (own?.trim() === 'initial') return undefined;
    if (own !== undefined) return this.substitute(own, element, custom, depth + 1);
    const registration = this.stylesheet.registered.get(name);
    if (registration?.inherits !== false) {
      for (let current = element.parent; current; current = current.parent) {
        if (current.outside) continue;
        const inherited = this.compute(current).custom;
        const value = inherited.get(name);
        if (value?.trim() === 'initial') return undefined;
        if (value !== undefined) return this.substitute(value, current, inherited, depth + 1);
      }
    }
    return registration?.initial;
  }

  private tokenFor(
    part: string,
    source: string,
    element: StyledElement,
    custom: Map<string, string>,
  ): string | undefined {
    const wanted = parseColor(part);
    if (!wanted) return undefined;
    for (const [, name = ''] of source.matchAll(/var\(\s*(--[\w-]+)/g)) {
      const value =
        this.variable(name, element, custom, 0) ?? this.fallbackOf(name, source, element, custom);
      const color = value === undefined ? undefined : parseColor(value);
      if (color && sameColor(color, wanted)) return name;
    }
    return /var\(\s*(--[\w-]+)/.exec(source)?.[1];
  }

  private fallbackOf(
    name: string,
    source: string,
    element: StyledElement,
    custom: Map<string, string>,
  ): string | undefined {
    const start = source.indexOf(name);
    return start < 0 ? undefined : this.substitute(`var(${source.slice(start)}`, element, custom, 0);
  }
}
