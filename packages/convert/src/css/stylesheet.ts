import postcss, { type AtRule, type Container, type Rule } from 'postcss';
import parseSelectors, { type Node, type Selector } from 'postcss-selector-parser';

import { specificity } from './selector.ts';

export interface Declaration {
  property: string;
  value: string;
  important: boolean;
}

export interface StyleRule {
  selector: Selector;
  specificity: number;
  layer: string;
  order: number;
  conditions: string[];
  declarations: Declaration[];
}

const SKIPPED = new Set(['keyframes', 'font-face', 'property', 'container', 'starting-style', 'page']);

const BROWSER_DEFAULTS = `
  @layer browser {
    html, body, div, section, article, main, header, footer, nav, aside, form, fieldset, figure,
    p, ul, ol, li, dl, dt, dd, h1, h2, h3, h4, h5, h6, hr, pre, blockquote { display: block }
    button, input, select, textarea { display: inline-block; font-size: 13.333px }
    button { text-align: center; padding: 1px 6px; border: 2px solid #000; background-color: #efefef }
    b, strong, th { font-weight: 700 }
    i, em { font-style: italic }
    a { color: #0000ee; cursor: pointer; text-decoration: underline }
    code, pre, kbd, samp { font-family: monospace; font-size: 13px }
    p, dl { margin-top: 16px; margin-bottom: 16px }
    ul, ol { margin-top: 16px; margin-bottom: 16px; padding-left: 40px }
    h1 { font-size: 32px; font-weight: 700; margin: 21px 0 }
    h2 { font-size: 24px; font-weight: 700; margin: 20px 0 }
    h3 { font-size: 18.72px; font-weight: 700; margin: 19px 0 }
    h4 { font-weight: 700; margin: 21px 0 }
    body { margin: 8px }
  }
`;

export class Stylesheet {
  readonly classes = new Set<string>();
  readonly registered = new Map<string, { initial: string | undefined; inherits: boolean }>();
  readonly layers: string[] = [];
  private readonly byClass = new Map<string, StyleRule[]>();
  private readonly byTag = new Map<string, StyleRule[]>();
  private readonly general: StyleRule[] = [];
  private count = 0;

  constructor(sources: string[]) {
    for (const source of [BROWSER_DEFAULTS, ...sources]) {
      const root = postcss.parse(source);
      this.read(root, '', [], undefined);
    }
  }

  candidates(tag: string, classes: string[]): StyleRule[] {
    return [
      ...this.general,
      ...(this.byTag.get(tag) ?? []),
      ...classes.flatMap((name) => this.byClass.get(name) ?? []),
    ];
  }

  classStartingWith(prefix: string): string | undefined {
    for (const name of this.classes) {
      if (name.startsWith(prefix)) return name;
    }
    return undefined;
  }

  attributeValues(attribute: string, classes: string[]): string[] {
    const values = new Set<string>();
    for (const rule of classes.flatMap((name) => this.byClass.get(name) ?? [])) {
      for (const compound of compoundsOf(rule.selector)) {
        const found: string[] = [];
        let isOurs = false;
        for (const node of compound) {
          if (node.type === 'class' && classes.includes(node.value)) isOurs = true;
          if (node.type === 'attribute' && node.attribute === attribute && node.operator === '=' && node.value) {
            found.push(node.value);
          }
        }
        if (isOurs) for (const value of found) values.add(value);
      }
    }
    return [...values].sort();
  }

  layerRank(layer: string): number {
    return layer === '' ? this.layers.length : this.layers.indexOf(layer);
  }

  private read(
    container: Container,
    layer: string,
    conditions: string[],
    parent: string | undefined,
  ): void {
    container.each((node) => {
      if (node.type === 'rule') this.readRule(node, layer, conditions, parent);
      if (node.type === 'atrule') this.readAtRule(node, layer, conditions, parent);
    });
  }

  private readAtRule(
    node: AtRule,
    layer: string,
    conditions: string[],
    parent: string | undefined,
  ): void {
    if (node.name === 'property') {
      this.readProperty(node);
      return;
    }
    if (SKIPPED.has(node.name) || node.name.endsWith('keyframes')) return;
    if (node.name === 'layer') {
      const names = node.params.split(',').map((name) => name.trim());
      for (const name of names) this.addLayer(layer ? `${layer}.${name}` : name);
      if (node.nodes) this.read(node, layer ? `${layer}.${names[0]}` : (names[0] ?? ''), conditions, parent);
      return;
    }
    if (!node.nodes) return;
    const condition = `${node.name} ${node.params}`;
    if (parent && node.nodes.some((child) => child.type === 'decl')) {
      this.addRule(parent, node, layer, [...conditions, condition]);
    }
    this.read(node, layer, [...conditions, condition], parent);
  }

  private readProperty(node: AtRule): void {
    let initial: string | undefined;
    let inherits = true;
    node.walkDecls((declaration) => {
      if (declaration.prop === 'initial-value') initial = declaration.value;
      if (declaration.prop === 'inherits') inherits = declaration.value !== 'false';
    });
    this.registered.set(node.params.trim(), { initial, inherits });
  }

  private addLayer(name: string): void {
    if (!this.layers.includes(name)) this.layers.push(name);
  }

  private readRule(
    node: Rule,
    layer: string,
    conditions: string[],
    parent: string | undefined,
  ): void {
    const selector = nest(node.selector, parent);
    this.addRule(selector, node, layer, conditions);
    this.read(node, layer, conditions, selector);
  }

  private addRule(selector: string, node: Container, layer: string, conditions: string[]): void {
    const declarations: Declaration[] = [];
    node.each((child) => {
      if (child.type !== 'decl') return;
      const isCustom = child.prop.startsWith('--');
      declarations.push({
        property: isCustom ? child.prop : child.prop.toLowerCase(),
        value: child.value,
        important: child.important ?? false,
      });
    });
    if (declarations.length === 0) return;

    for (const parsed of parseSelectors().astSync(selector).nodes) {
      const rule: StyleRule = {
        selector: parsed,
        specificity: specificity(parsed),
        layer,
        order: this.count,
        conditions,
        declarations,
      };
      this.count += 1;
      this.index(rule);
    }
  }

  private index(rule: StyleRule): void {
    rule.selector.walkClasses((node) => {
      this.classes.add(node.value);
    });
    const nodes = rule.selector.nodes;
    let className: string | undefined;
    let tagName: string | undefined;
    for (let position = nodes.length - 1; position >= 0; position -= 1) {
      const node = nodes[position];
      if (!node || node.type === 'combinator') break;
      if (node.type === 'class') className = node.value;
      if (node.type === 'tag') tagName = node.value.toLowerCase();
    }
    if (className) push(this.byClass, className, rule);
    else if (tagName) push(this.byTag, tagName, rule);
    else this.general.push(rule);
  }
}

function compoundsOf(selector: Selector): Node[][] {
  const compounds: Node[][] = [[]];
  for (const node of selector.nodes) {
    if (node.type === 'combinator') compounds.push([]);
    else compounds.at(-1)?.push(...withInside(node));
  }
  return compounds;
}

function withInside(node: Node): Node[] {
  return node.type === 'pseudo' || node.type === 'selector' ? [node, ...node.nodes.flatMap(withInside)] : [node];
}

function nest(selector: string, parent: string | undefined): string {
  if (!parent) return selector;
  return selector.includes('&')
    ? selector.replaceAll('&', `:is(${parent})`)
    : `:is(${parent}) ${selector}`;
}

function push(map: Map<string, StyleRule[]>, key: string, rule: StyleRule): void {
  const list = map.get(key);
  if (list) list.push(rule);
  else map.set(key, [rule]);
}
