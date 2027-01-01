import type ts from 'typescript';

import { Cascade, type Theme } from '../css/cascade.ts';
import { parseColor } from '../css/color.ts';
import type { StyledElement } from '../css/selector.ts';
import type { Stylesheet } from '../css/stylesheet.ts';
import { ThemeTokens } from '../gpui/theme.ts';
import { iconFor, type IconUse } from '../libraries/icons.ts';
import { type Adapted, type Adapter, type Plan, plan, type Use } from '../libraries/plan.ts';
import { primer } from '../libraries/primer.ts';
import { Evaluator } from '../react/evaluate.ts';
import type { Project } from '../react/project.ts';
import { type ComponentSource, literal, NOTHING, type Value } from '../react/values.ts';
import { ComponentWriter, type RustComponent } from './component.ts';
import type { Looks } from './looks.ts';
import { snakeCase } from './names.ts';

export type Found =
  | Adapted
  | { kind: 'component'; component: ComponentSource; props: Map<string, Value>; children: Value[] }
  | { kind: 'slot'; name: string };

const LIBRARIES: Record<string, Record<string, Adapter>> = { '@primer/react': primer };
const NEEDS_NATIVE = new Set(['input', 'textarea', 'select', 'video', 'audio', 'canvas', 'iframe', 'webview', 'svg', 'dialog', 'table']);

export interface DroppedStyle {
  property: string;
  value: string;
  file: string;
  line: number;
}

function describePlace(element: StyledElement): string {
  const parts: string[] = [];
  for (let current: StyledElement | undefined = element; current && !current.outside; current = current.parent) {
    parts.push(`${current.tag}.${current.classes.join('.')}${JSON.stringify(current.attributes)}`);
  }
  return parts.join(' < ');
}

function withoutName(component: RustComponent): string {
  return component.code.replaceAll(new RegExp(`\\b${component.name}\\b`, 'g'), 'Component');
}

export class Converter {
  readonly project: Project;
  readonly evaluator: Evaluator;
  readonly cascades: Cascade[];
  readonly first: Cascade;
  readonly outside: StyledElement;
  readonly tokens: ThemeTokens;
  readonly icons = new Map<string, IconUse>();
  readonly droppedStyles: DroppedStyle[] = [];
  readonly notes = new Map<string, number>();
  readonly entries: RustComponent[] = [];
  readonly looks = new WeakMap<StyledElement, Looks>();
  private readonly stylesheet: Stylesheet;
  private readonly versions = new Map<ts.Node, Map<string, RustComponent>>();
  private readonly busy = new Set<ts.Node>();
  private readonly components: RustComponent[] = [];

  constructor(project: Project, stylesheet: Stylesheet, themes: Theme[], size: { width: number; height: number }) {
    this.project = project;
    this.stylesheet = stylesheet;
    this.evaluator = new Evaluator(project);
    this.outside = { tag: '', classes: [], attributes: {}, outside: true };
    this.cascades = themes.map((theme) => new Cascade(stylesheet, theme, size, this.outside));
    const [first] = this.cascades;
    if (!first) throw new Error('At least one theme is needed');
    this.first = first;
    this.tokens = new ThemeTokens(themes.map((theme) => theme.name));
    this.hintColors();
  }

  start(source: ComponentSource): void {
    const component = this.convert(source);
    if (component && !this.entries.includes(component)) this.entries.push(component);
  }

  convert(source: ComponentSource, around: StyledElement = this.outside): RustComponent | undefined {
    const place = describePlace(around);
    const versions = this.versions.get(source.declaration) ?? new Map<string, RustComponent>();
    this.versions.set(source.declaration, versions);
    const known = versions.get(place);
    if (known) return known;
    if (this.busy.has(source.declaration)) return undefined;
    this.busy.add(source.declaration);
    const component = this.unique(source, around, [...versions.values()]);
    this.busy.delete(source.declaration);
    versions.set(place, component);
    return component;
  }

  finished(): RustComponent[] {
    return this.components;
  }

  valuesOf(attribute: string, classes: string[]): string[] {
    return this.stylesheet.attributeValues(attribute, classes);
  }

  private unique(source: ComponentSource, around: StyledElement, others: RustComponent[]): RustComponent {
    const component = new ComponentWriter(this, source, around).write();
    const same = others.find((other) => withoutName(other) === withoutName(component));
    if (same) return { ...same, childrenPlace: component.childrenPlace };
    let name = component.name;
    for (let number = 2; this.components.some((other) => other.name === name); number += 1) {
      name = `${component.name}${number}`;
    }
    if (name !== component.name) {
      const module = snakeCase(name);
      for (const item of component.items) item.module = module;
      component.code = component.code.replaceAll(new RegExp(`\\b${component.name}\\b`, 'g'), name);
      component.name = name;
      component.module = module;
    }
    this.components.push(component);
    return component;
  }

  adapt(value: Extract<Value, { kind: 'jsx' | 'created' }>): Found {
    const tag = value.kind === 'jsx' ? this.evaluator.tag(value.node, value.scope) : value.tag;
    const props = value.kind === 'jsx' ? this.evaluator.attributes(value.node, value.scope) : value.props;
    const children =
      value.kind === 'created'
        ? value.children
        : 'children' in value.node
          ? this.evaluator.children(value.node.children, value.scope)
          : [];
    const given = props.get('children') ?? this.writtenByCode(value);
    return this.find(tag, props, children.length === 0 && given ? [given] : children, value.node);
  }

  useIcon(module: string, name: string): IconUse | undefined {
    const icon = iconFor(module, name);
    if (icon) this.icons.set(icon.path, icon);
    return icon;
  }

  note(what: string): void {
    this.notes.set(what, (this.notes.get(what) ?? 0) + 1);
  }

  dropStyle(property: string, value: string, node: ts.Node): void {
    const file = node.getSourceFile();
    const line = file.getLineAndCharacterOfPosition(node.getStart(file)).line + 1;
    const entry = { property, value, file: this.project.relative(file), line };
    const known = this.droppedStyles.some(
      (other) => other.property === property && other.file === entry.file && other.line === line,
    );
    if (!known) this.droppedStyles.push(entry);
  }

  private writtenByCode(value: Extract<Value, { kind: 'jsx' | 'created' }>): Value | undefined {
    if (value.kind !== 'jsx') return undefined;
    const opening = 'openingElement' in value.node ? value.node.openingElement : value.node;
    const reference = opening.attributes.properties.find((entry) => entry.name?.getText() === 'ref');
    const name = /\{\s*(\w+)\s*\}/.exec(reference?.getText() ?? '')?.[1];
    return name ? value.scope.get(`written:${name}`) : undefined;
  }

  private find(tag: Value, props: Map<string, Value>, children: Value[], node: ts.Node): Found {
    const use: Use = {
      name: '',
      props,
      children,
      node,
      className: (prefix) => this.stylesheet.classStartingWith(prefix),
      call: (target, inputs) => this.evaluator.apply(target, inputs),
      skip: (what) => this.evaluator.skip(what, node),
    };
    switch (tag.kind) {
      case 'literal':
        return this.intrinsic(String(tag.value), use);
      case 'component':
        return { kind: 'component', component: tag.component, props, children };
      case 'external':
        return this.external(tag, use);
      case 'choose': {
        const sides = [tag.yes, tag.no];
        const simple = sides.find((side) => side.kind === 'literal' && typeof side.value === 'string');
        if (simple) return this.find(simple, props, children, node);
        return this.iconPlan(tag, use);
      }
      case 'data':
      case 'match':
      case 'or':
        return this.iconPlan(tag, use);
      default:
        return this.slot('unknown', node);
    }
  }

  private intrinsic(name: string, use: Use): Found {
    if (name === 'img') return plan('img', use, { image: use.props.get('src') ?? NOTHING, children: [] });
    if (name === 'br') return { kind: 'values', items: [literal('\n')] };
    if (NEEDS_NATIVE.has(name)) return this.slot(name, use.node);
    return plan(name, use);
  }

  private external(tag: Extract<Value, { kind: 'external' }>, use: Use): Found {
    const name = tag.name.replace(/^(React|default|\*)\./, '');
    if (name === 'Fragment' || name === 'StrictMode' || name === 'Suspense') return { kind: 'values', items: use.children };
    if (name === 'Trans') return { kind: 'values', items: use.children };
    if (iconFor(tag.module, name)) return this.iconPlan(tag, use);
    const adapter = LIBRARIES[tag.module]?.[name];
    return adapter?.({ ...use, name }) ?? this.slot(name, use.node);
  }

  private iconPlan(source: Value, use: Use): Found {
    const size = use.props.get('size') ?? use.props.get('width');
    const base = plan('svg', use, { icon: source, size, children: [] });
    if (base.kind === 'plan') (base.plan as Plan).spread = undefined;
    return base;
  }

  private slot(name: string, node: ts.Node): Found {
    this.evaluator.skip(`<${name}> needs a native version`, node);
    return { kind: 'slot', name };
  }

  private hintColors(): void {
    const colorOf = (names: string[], fallback: string) =>
      new Map(
        this.cascades.map((cascade) => {
          const found = names
            .map((name) => cascade.resolve(`var(${name})`, cascade.body))
            .map((text) => (text ? parseColor(text) : undefined))
            .find((color) => color !== undefined);
          return [cascade.theme.name, found ?? parseColor(fallback) ?? { red: 0, green: 0, blue: 0, alpha: 1 }] as const;
        }),
      );
    this.tokens.use('hint_background', colorOf(['--tooltip-bgColor', '--tooltip', '--popover'], '#25292e'));
    this.tokens.use('hint_text', colorOf(['--tooltip-fgColor', '--tooltip-foreground', '--popover-foreground'], '#ffffff'));
  }
}
