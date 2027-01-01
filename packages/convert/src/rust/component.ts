import ts from 'typescript';

import { AT_REST, type Computed, type Style } from '../css/cascade.ts';
import { parseLength } from '../css/length.ts';
import type { StyledElement } from '../css/selector.ts';
import { printStyle } from '../gpui/style.ts';
import { pixels } from '../gpui/theme.ts';
import type { Plan } from '../libraries/plan.ts';
import { calleeName } from '../react/evaluate.ts';
import type { Scope } from '../react/scope.ts';
import {
  bare,
  type ComponentSource,
  type Data,
  isNothing,
  knownAs,
  leaves,
  literalText,
  negate,
  NOTHING,
  substitute,
  usesIndex,
  type Value,
} from '../react/values.ts';
import type { Converter } from './converter.ts';
import {
  defaultOf,
  type Field,
  type ItemType,
  nameFields,
  type Owner,
  rustType,
  sameData,
  typeOf,
  useListLengths,
  type Want,
} from './fields.ts';
import { type Group, join, type Look, type Looks, looksOf } from './looks.ts';
import { decimal, kebabCase, pascalCase, quoted, snakeCase } from './names.ts';

export interface RustComponent {
  name: string;
  module: string;
  file: string;
  fields: Field[];
  items: ItemType[];
  takesChildren: boolean;
  stateful: boolean;
  inline: boolean;
  childrenPlace: StyledElement | undefined;
  code: string;
  elements: number;
}

interface Place {
  parent: StyledElement;
  root?: boolean;
  item?: Owner | undefined;
}

type ThemedStyle = Map<string, Map<string, { value: string; token: string | undefined }>>;
type Changes = Map<string, ThemedStyle>;

const OPEN = '\u0001';
const CLOSE = '\u0002';
const ROOT_ID = `${OPEN}ID${CLOSE}`;
const HOVER = new Set(['hover']);
const PRESSED = new Set(['hover', 'active']);
const FOCUSED = new Set(['focus', 'focus-visible', 'focus-within']);
const NOT = new Set<string>();
const FLOWING = new Set(['block', 'inline', 'inline-block', 'list-item']);
const TEXT_STYLES = /^(color|background-color|font-family|font-weight|font-style|text-decoration.*)$/;

export class ComponentWriter {
  private readonly converter: Converter;
  private readonly source: ComponentSource;
  private readonly around: StyledElement;
  private childrenPlace: StyledElement | undefined;
  private readonly owner: Owner = { depth: 0, variable: 'self', index: '', usesIndex: false, fields: [] };
  private readonly open: Owner[] = [this.owner];
  private readonly everyField: Field[] = [];
  private readonly items: ItemType[] = [];
  private readonly groupNames = new Map<StyledElement, string>();
  private readonly spans = new Set<StyledElement>();
  private readonly ids = new Map<string, number>();
  private readonly certain: string[] = [];
  private readonly claimed = new Set<string>();
  private readonly lets: { value: Value; name: string; code: string; isText: boolean }[] = [];
  private takesChildren = false;
  private statefulParts = 0;
  private elements = 0;

  constructor(converter: Converter, source: ComponentSource, around: StyledElement) {
    this.converter = converter;
    this.source = source;
    this.around = around;
  }

  write(): RustComponent {
    const value = this.converter.evaluator.component(this.source);
    const place = { parent: this.around, root: true };
    const body = this.isSingle(value) ? this.node(value, place) : this.anyElement(value, place);
    const inline = this.isInline(value, this.around) === 'box';
    const stateful = this.statefulParts > 0;
    const lengths = useListLengths(this.owner);
    nameFields(this.owner.fields, ['id', 'children']);
    for (const length of lengths) length.name = `${length.lengthOf?.name}_length`;
    const name = pascalCase(this.source.name);
    const lines = [
      ...lengths.map((length) => `let ${length.name} = self.${length.lengthOf?.name}.len() as f32;\n`),
      ...this.lets.map((entry) => `let ${entry.name} = ${entry.code};\n`),
    ].join('');
    const holdsId = body.includes(ROOT_ID) || body.includes('self.id');
    const whole = stateful && !holdsId ? `div()${ROOT_ID}.child(${body})` : body;
    const finished = this.cloneLets(this.finish(lines + whole)).replaceAll(ROOT_ID, stateful ? '.id(self.id)' : '');
    return {
      name,
      module: snakeCase(this.source.name),
      file: this.converter.project.relative(this.source.file),
      fields: this.owner.fields,
      items: this.items,
      takesChildren: this.takesChildren,
      stateful,
      inline,
      childrenPlace: this.childrenPlace,
      code: this.print(name, finished, stateful),
      elements: this.elements,
    };
  }

  private print(name: string, body: string, stateful: boolean): string {
    const all = [...this.owner.fields, ...this.items.flatMap((item) => item.fields)];
    const fieldLines = this.owner.fields.map((field) => `pub ${field.name}: ${rustType(field)},`);
    if (stateful) fieldLines.unshift('pub id: SharedString,');
    if (this.takesChildren) fieldLines.push('pub children: Vec<AnyElement>,');
    const defaults = this.owner.fields.map(defaultOf);
    const custom = defaults.some((value) => value !== undefined);
    const derive = custom ? 'IntoElement' : 'Default, IntoElement';

    const parts = [
      ...this.items.filter((item) => !item.plain).map(printItem),
      `#[derive(${derive})]\npub struct ${name} {\n${fieldLines.join('\n')}\n}`,
    ];
    if (custom) {
      const values = this.owner.fields.map((field, index) => `${field.name}: ${defaults[index] ?? 'Default::default()'},`);
      if (stateful) values.unshift('id: SharedString::default(),');
      if (this.takesChildren) values.push('children: Vec::new(),');
      parts.push(`impl Default for ${name} {\nfn default() -> Self {\nSelf {\n${values.join('\n')}\n}\n}\n}`);
    }
    if (this.takesChildren) {
      parts.push(
        `impl ParentElement for ${name} {\nfn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {\nself.children.extend(elements);\n}\n}`,
      );
    }
    const usesTheme = body.includes('theme.');
    const usesWindow = /\bwindow\./.test(body);
    const theme = usesTheme ? 'let theme = Theme::of(cx);\n' : '';
    parts.push(
      `impl RenderOnce for ${name} {\nfn render(self, ${usesWindow ? 'window' : '_window'}: &mut Window, ${usesTheme ? 'cx' : '_cx'}: &mut App) -> impl IntoElement {\n${theme}${body}\n}\n}`,
    );
    return `${this.imports(parts.join('\n\n'), all)}\n\n${parts.join('\n\n')}\n`;
  }

  private imports(code: string, fields: Field[]): string {
    const has = (pattern: RegExp) => pattern.test(code);
    const names = [
      has(/\bAnyElement\b/) && 'AnyElement',
      'App',
      has(/\bBoxShadow\b/) && 'BoxShadow',
      has(/\bFontWeight\b/) && 'FontWeight',
      has(/\bMouseButton\b/) && 'MouseButton',
      has(/\bSharedString\b/) && 'SharedString',
      has(/\bStyleRefinement\b/) && 'StyleRefinement',
      'Window',
      has(/(?<![.\w])div\(/) && 'div',
      has(/(?<![.\w])img\(/) && 'img',
      has(/(?<![.\w])point\(/) && 'point',
      has(/(?<![.\w])px\(/) && 'px',
      has(/(?<![.\w])relative\(/) && 'relative',
    ].filter((name) => name !== false);
    const support = [
      has(/\bAction\b/) && 'Action',
      has(/(?<![.\w])hint\(/) && 'hint',
      has(/(?<![.\w])icon\(/) && 'icon',
      has(/(?<![.\w])line\(/) && 'line',
      has(/(?<![.\w])span\(/) && 'span',
    ].filter((name) => name !== false);
    const own = new Set([pascalCase(this.source.name), ...this.items.map((item) => item.name)]);
    const others = new Map<string, Set<string>>();
    const use = (module: string, name: string) => {
      if (own.has(name) || !new RegExp(`\\b${name}\\b`).test(code)) return;
      others.set(module, (others.get(module) ?? new Set()).add(name));
    };
    for (const component of this.converter.finished()) use(component.module, component.name);
    for (const field of fields) if (field.item && !field.item.plain) use(field.item.module, field.item.name);

    const local = [...others].map(([module, set]) => `use super::${module}::{${[...set].sort().join(', ')}};`);
    if (support.length > 0) local.push(`use super::support::{${support.join(', ')}};`);
    if (code.includes('Theme::of')) local.push('use super::theme::Theme;');
    return `use gpui::prelude::*;\nuse gpui::{${names.join(', ')}};\n\n${local.sort().join('\n')}`;
  }

  private cloneLets(code: string): string {
    return this.lets.reduce((text, entry) => {
      if (!entry.isText) return text;
      const uses = text.split(`${OPEN}L${entry.name}${CLOSE}`);
      return uses.join(uses.length > 2 ? `${entry.name}.clone()` : entry.name);
    }, code);
  }

  private letName(named: Extract<Value, { kind: 'named' }>, isText: boolean): string | undefined {
    if (this.ownerOfAll(named).depth > 0 || usesIndex(named.value)) return undefined;
    const known = this.lets.find((entry) => entry.value === named.value && entry.isText === isText);
    if (known) return known.name;
    const code = isText ? this.shared(named.value) : this.flag(named.value);
    const wanted = snakeCase(named.name);
    let name = wanted;
    for (let number = 2; this.lets.some((entry) => entry.name === name); number += 1) name = `${wanted}_${number}`;
    this.lets.push({ value: named.value, name, code, isText });
    return name;
  }

  private ownerOfAll(value: Value): Owner {
    return leaves(value)
      .map((leaf) => this.ownerOf(leaf))
      .reduce((deepest, owner) => (owner.depth > deepest.depth ? owner : deepest), this.owner);
  }

  private looks(plan: Plan): Looks {
    return looksOf(plan, (attribute, classes) => this.converter.valuesOf(attribute, classes));
  }

  private isSingle(value: Value): boolean {
    return value.kind === 'jsx' || value.kind === 'created';
  }

  private node(value: Value, place: Place): string {
    if (value.kind !== 'jsx' && value.kind !== 'created') return this.anyElement(value, place);
    const adapted = this.converter.adapt(value);
    switch (adapted.kind) {
      case 'plan':
        return this.element(adapted.plan, place, value.node);
      case 'values':
        return this.anyElement({ kind: 'sequence', items: adapted.items }, place);
      case 'tooltip':
        return this.withTooltip(adapted.child, adapted.text, place);
      case 'component':
        return this.component(adapted.component, adapted.props, adapted.children, place);
      case 'slot':
        return this.slot(adapted.name, value.node, place);
    }
  }

  private withTooltip(child: Value, text: Value, place: Place): string {
    if (child.kind === 'jsx' || child.kind === 'created') {
      const adapted = this.converter.adapt(child);
      if (adapted.kind === 'plan') return this.element({ ...adapted.plan, tooltip: text }, place, child.node);
    }
    const plan: Plan = {
      tag: 'div',
      classes: [],
      attributes: new Map(),
      inline: {},
      children: [child],
      events: new Map(),
      tooltip: text,
    };
    return this.element(plan, place, this.source.declaration);
  }

  private slot(name: string, node: ts.Node, place: Place): string {
    const file = node.getSourceFile();
    const line = file.getLineAndCharacterOfPosition(node.getStart(file)).line + 1;
    const data: Data = {
      kind: 'data',
      root: { kind: 'computed', name, source: `<${name}> in ${this.converter.project.relative(file).split('/').at(-1)}:${line}` },
      path: [],
      shape: { kind: 'element' },
      inputs: [],
    };
    return `div()${place.root ? ROOT_ID : ''}.children(${this.take(data, 'element')})`;
  }

  private element(plan: Plan, place: Place, node: ts.Node): string {
    this.elements += 1;
    const looks = this.looks(plan);
    const resting = join(looks.always, ...looks.groups.map((group) => group.otherwise));
    const element = this.styled(plan, resting, place.parent);
    this.converter.looks.set(element, looks);
    const before = this.statefulParts;
    const style = this.lookCalls(plan, looks, element, node);
    const display = this.converter.first.compute(element).style.get('display')?.value ?? 'inline';

    const children = this.withSpread(plan);
    const line = FLOWING.has(display) ? this.line(children, element) : undefined;
    const layout = line ? { calls: (calls: string) => calls } : this.flow(children, element, display);
    const inside = line ?? this.childCalls(children, { parent: element, item: place.item });
    const events = this.eventCalls(plan, node);

    const isStateful = events !== '' || /\.(active|overflow_[xy]_scroll)\(/.test(style);
    if (isStateful) this.statefulParts += 1;
    const id = this.idCall(plan, place, isStateful, this.statefulParts > before);
    const group = this.groupCall(element);
    if (place.root && children.length === 0 && !isStateful && style === '' && !plan.image && !plan.icon) {
      return `div()${ROOT_ID}`;
    }
    const { base, size } = this.base(plan, element);
    const passed = looks.passed.map((value) => this.passedStyle(value)).join('');
    return `${base}${id}${group}${layout.calls(style)}${size}${passed}${events}${inside}`;
  }

  private base(plan: Plan, element: StyledElement): { base: string; size: string } {
    const style = this.converter.first.compute(element).style;
    const sized = style.has('width') || style.has('height');
    const size = plan.size && !sized ? this.sizeCall(plan.size) : '';
    if (plan.icon) return { base: `icon(${this.icon(plan.icon)})`, size };
    if (plan.image) return { base: `img(${this.shared(plan.image)})`, size };
    return { base: 'div()', size };
  }

  private sizeCall(value: Value): string {
    const text = literalText(value);
    if (text !== undefined) {
      const length = parseLength(/^\d+(\.\d+)?$/.test(text) ? `${text}px` : text);
      return length?.unit === 'px' ? `.size(${pixels(length.value)})` : '';
    }
    return `.size(px(${this.number(value)}))`;
  }

  private withSpread(plan: Plan): Value[] {
    if (!plan.spread || plan.icon || plan.image) return plan.children;
    const rest = plan.spread;
    if (rest.kind !== 'rest' || rest.of.kind !== 'object') return plan.children;
    const click = rest.of.entries.get('onClick');
    if (click && plan.tag === 'button' && !plan.events.has('onClick')) plan.events.set('onClick', asAction(click));
    if (plan.children.length > 0) return plan.children;
    const children = rest.of.entries.get('children');
    return children ? [children] : [];
  }

  private idCall(plan: Plan, place: Place, isStateful: boolean, holdsState: boolean): string {
    if (place.root) return ROOT_ID;
    if (place.item && holdsState) {
      place.item.usesIndex = true;
      return `.id((${quoted(kebabCase(place.item.variable))}, ${place.item.index}))`;
    }
    if (!isStateful) return '';
    const given = literalText(plan.attributes.get('data-testid'));
    return `.id(${quoted(this.uniqueId(given ?? this.eventName(plan) ?? this.source.name))})`;
  }

  private eventName(plan: Plan): string | undefined {
    const click = plan.events.get('onClick');
    const target = click && this.actionTarget(click).target;
    return target?.path.at(-1) ?? target?.root.name;
  }

  private uniqueId(text: string): string {
    const name = kebabCase(text);
    const count = (this.ids.get(name) ?? 0) + 1;
    this.ids.set(name, count);
    return count === 1 ? name : `${name}-${count}`;
  }

  private groupCall(element: StyledElement): string {
    const named = this.groupNames.get(element) ?? element.classes.find((name) => /^group(\/|$)/.test(name));
    return named ? `.group(${quoted(named)})` : '';
  }

  private styled(plan: Plan, look: Look, parent: StyledElement): StyledElement {
    return {
      tag: plan.icon ? 'svg' : plan.tag,
      classes: look.classes,
      attributes: look.attributes,
      inline: plan.inline,
      parent,
    };
  }

  private lookCalls(plan: Plan, looks: Looks, element: StyledElement, node: ts.Node): string {
    const resting = this.changes(element, plan);
    const moved = new Set<string>();
    const branches = looks.groups.map((group) => this.branches(plan, looks, group, element.parent, resting, moved));
    const kept = new Map([...resting].map(([state, style]) => [state, without(style, state === '' ? moved : NOT)]));
    for (const state of ['hover', 'group', 'active']) if (moved.has(state)) kept.delete(state);

    let calls = this.stateCalls(kept, element, node, false);
    for (const branch of branches) calls += this.branchCalls(branch, resting, moved, element, node);
    return calls;
  }

  private branches(
    plan: Plan,
    looks: Looks,
    group: Group,
    parent: StyledElement | undefined,
    resting: Changes,
    moved: Set<string>,
  ): { group: Group; changes: Changes[]; moved: Set<string> } {
    const others = looks.groups.filter((other) => other !== group).map((other) => other.otherwise);
    const own = new Set<string>();
    const changes = group.alternatives.map((alternative) => {
      const look = join(looks.always, ...others, alternative.look);
      return this.changes(this.styled(plan, look, parent ?? this.converter.outside), plan);
    });
    const plainRest = resting.get('') ?? new Map();
    for (const change of changes) {
      for (const property of plainRest.keys()) if (!change.get('')?.has(property)) own.add(property);
      for (const state of ['hover', 'group', 'active']) {
        if (signature(change.get(state)) !== signature(resting.get(state))) own.add(state);
      }
    }
    for (const property of own) moved.add(property);
    return { group, changes, moved: own };
  }

  private branchCalls(
    branch: { group: Group; changes: Changes[]; moved: Set<string> },
    resting: Changes,
    moved: Set<string>,
    element: StyledElement,
    node: ts.Node,
  ): string {
    const plainRest: ThemedStyle = resting.get('') ?? new Map();
    const callsFor = (change: Changes, isRest: boolean) => {
      const plain: ThemedStyle = new Map();
      for (const [property, values] of change.get('') ?? []) {
        const same = signatureOf(values) === signatureOf(plainRest.get(property));
        if (branch.moved.has(property) || (!isRest && !same)) plain.set(property, values);
      }
      const part: Changes = new Map([['', withWholeBorder(plain, change.get('') ?? new Map())]]);
      for (const state of ['hover', 'group', 'active']) {
        const style = change.get(state);
        if (style && branch.moved.has(state)) part.set(state, style);
      }
      return this.stateCalls(part, element, node, true);
    };
    const choices = branch.group.alternatives.map((alternative, index) => ({
      ...alternative,
      calls: callsFor(branch.changes[index] ?? new Map(), false),
    }));
    const otherwise = callsFor(resting, true);
    if (otherwise === '' && choices.every((choice) => choice.calls === '')) return '';

    const [only] = choices;
    if (choices.length === 1 && only) {
      if (otherwise === '') return `.when(${this.flag(only.test)}, |this| this${only.calls})`;
      if (only.calls === '') return `.when(${this.flag(negate(only.test))}, |this| this${otherwise})`;
      return `.when_else(${this.flag(only.test)}, |this| this${only.calls}, |this| this${otherwise})`;
    }
    const subject = branch.group.subject;
    if (subject?.kind === 'data') {
      const arms = choices
        .filter((choice) => choice.calls !== otherwise)
        .map((choice) => `${quoted(choice.literal ?? '')} => this${choice.calls},`);
      if (arms.length === 0) return `.map(|this| this${otherwise})`;
      return `.map(|this| match ${this.read(subject, 'text')}.as_ref() {\n${arms.join('\n')}\n_ => this${otherwise},\n})`;
    }
    const chain = choices.map((choice) => `if ${this.flag(choice.test)} { this${choice.calls} }`);
    return `.map(|this| ${chain.join(' else ')} else { this${otherwise} })`;
  }

  private changes(element: StyledElement, plan: Plan): Changes {
    const result: Changes = new Map();
    const at = (self: Set<string>, ancestors: Set<string>) =>
      this.themed((cascade) => cascade.compute(element, { self, ancestors }));
    const rest = this.themed((cascade) => cascade.compute(element, AT_REST));
    result.set('', rest);

    const grouped = at(NOT, HOVER);
    const groupChange = difference(rest, grouped);
    if (groupChange.size > 0) {
      result.set('group', groupChange);
      const [ancestor] = this.converter.first.compute(element, { self: NOT, ancestors: HOVER }).hoveredAncestors;
      if (ancestor && !ancestor.outside && !this.groupNames.has(ancestor)) {
        const name = ancestor.classes.find((entry) => /^group(\/|$)/.test(entry)) ?? ancestor.classes[0];
        this.groupNames.set(ancestor, name ?? 'parent');
      }
    }
    const hovered = at(HOVER, HOVER);
    const hoverChange = difference(grouped, hovered);
    if (hoverChange.size > 0) result.set('hover', hoverChange);
    if (plan.events.size > 0) {
      const pressed = difference(hovered, at(PRESSED, HOVER));
      if (pressed.size > 0) result.set('active', pressed);
    }
    if (difference(rest, at(FOCUSED, NOT)).size > 0) this.converter.note('keyboard focus styles');
    return result;
  }

  private themed(compute: (cascade: Converter['first']) => Computed): ThemedStyle {
    const result: ThemedStyle = new Map();
    for (const cascade of this.converter.cascades) {
      for (const [property, entry] of compute(cascade).style) {
        const values = result.get(property) ?? new Map();
        values.set(cascade.theme.name, entry);
        result.set(property, values);
      }
    }
    return result;
  }

  private stateCalls(changes: Changes, element: StyledElement, node: ts.Node, asChange: boolean): string {
    let calls = '';
    for (const [state, style] of changes) {
      const printed = this.printed(style, element, node, asChange || state !== '');
      if (printed === '') continue;
      if (state === '') calls += printed;
      else if (state === 'group') calls += `.group_hover(${quoted(this.nearestGroup(element))}, |style| style${printed})`;
      else calls += `.${state}(|style| style${printed})`;
    }
    return calls;
  }

  private nearestGroup(element: StyledElement): string {
    for (let parent = element.parent; parent; parent = parent.parent) {
      if (parent.outside) break;
      const name = this.groupNames.get(parent) ?? parent.classes.find((entry) => /^group(\/|$)/.test(entry));
      if (name) return name;
    }
    return 'group';
  }

  private printed(style: ThemedStyle, element: StyledElement, node: ts.Node, asChange: boolean): string {
    const styles = new Map<string, Style>();
    for (const cascade of this.converter.cascades) styles.set(cascade.theme.name, new Map());
    for (const [property, values] of style) {
      if (this.spans.has(element) && !TEXT_STYLES.test(property)) {
        if (/^(padding|margin|border|font-size)/.test(property)) {
          this.converter.note('padding, borders and text size of words inside a line');
        }
        continue;
      }
      for (const [mode, entry] of values) styles.get(mode)?.set(property, entry);
    }
    const textColor = new Map<string, { value: string; token: string | undefined }>();
    for (const cascade of this.converter.cascades) {
      const color = cascade.inherited(element, 'color');
      if (color) textColor.set(cascade.theme.name, color);
    }
    const calls = printStyle({
      tokens: this.converter.tokens,
      styles,
      textColor,
      fontSize: this.fontSize(element),
      asChange,
      isPicture: element.tag === 'svg',
      dropped: (property, value) => this.converter.dropStyle(property, value, node),
    });
    return calls.join('');
  }

  private fontSize(element: StyledElement | undefined): number {
    if (!element) return 16;
    const own = element.outside ? undefined : this.converter.first.compute(element).style.get('font-size');
    const parent = () => this.fontSize(element.parent);
    const length = own && parseLength(own.value, 16);
    if (length?.unit === 'px') return own?.value.includes('em') && !own.value.includes('rem') ? parent() * (length.value / 16) : length.value;
    return parent();
  }

  private line(children: Value[], parent: StyledElement): string | undefined {
    const flat = joinText(children);
    const plans = flat.map((child) => this.spanPlan(child, parent));
    const isPlain = flat.every((child) => isText(child) || this.plainText(child, parent));
    if (isPlain || plans.includes(undefined)) return undefined;

    const parts: string[] = [];
    let together: string[] = [];
    const flush = () => {
      if (together.length > 0) parts.push(`[${together.join(', ')}]`);
      together = [];
    };
    for (const [index, child] of flat.entries()) {
      const spanned = plans[index] as Plan;
      const value = bare(child);
      if (value.kind === 'list') {
        flush();
        parts.push(this.rows(value, () => this.span(spanned, parent, value.node), true));
      } else together.push(this.span(spanned, parent, this.source.declaration));
    }
    flush();
    const [first = '[]', ...others] = parts;
    if (others.length === 0) return `.child(line(${first}))`;
    const start = first.startsWith('[') ? `${first}.into_iter()` : first;
    return `.child(line(${start}${others.map((part) => `.chain(${part})`).join('')}))`;
  }

  private spanPlan(given: Value, parent: StyledElement): Plan | undefined {
    if (isText(given)) {
      if (given.kind === 'data' && given.shape.optional) return undefined;
      return { tag: 'span', classes: [], attributes: new Map(), inline: {}, children: [given], events: new Map() };
    }
    const value = bare(given);
    if (value.kind === 'list') return this.isSingle(value.body) ? this.spanPlan(value.body, parent) : undefined;
    if (value.kind !== 'jsx' && value.kind !== 'created') return undefined;
    const adapted = this.converter.adapt(value);
    if (adapted.kind !== 'plan' || this.isInline(value, parent) !== 'box') return undefined;
    const { plan } = adapted;
    const isBusy = plan.icon || plan.image || plan.tooltip || plan.events.size > 0;
    const hasOnlyText = plan.children.length > 0 && plan.children.every(isText);
    return isBusy || !hasOnlyText ? undefined : plan;
  }

  private span(plan: Plan, parent: StyledElement, node: ts.Node): string {
    const looks = this.looks(plan);
    const resting = join(looks.always, ...looks.groups.map((group) => group.otherwise));
    const element = this.styled(plan, resting, parent);
    this.spans.add(element);
    this.elements += 1;
    const [text = NOTHING] = joinText(plan.children);
    return `span(${this.text(text)})${this.lookCalls(plan, looks, element, node)}`;
  }

  private flow(
    children: Value[],
    element: StyledElement,
    display: string,
  ): { calls: (style: string) => string } {
    const kinds = children.filter((child) => !isNothing(child)).map((child) => this.isInline(child, element));
    const boxes = kinds.filter((kind) => kind === 'box').length;
    const isMany = kinds.length > 1 || children.some((child) => bare(child).kind === 'list');
    const needsRow = FLOWING.has(display) && boxes > 0 && (isMany || display === 'block') && !kinds.includes('block');
    if (!needsRow) return { calls: (style) => style };
    const nowrap = this.converter.first.inherited(element, 'white-space')?.value === 'nowrap';
    const align = this.converter.first.inherited(element, 'text-align')?.value;
    const justify = align === 'center' ? '.justify_center()' : align === 'right' ? '.justify_end()' : '';
    const middle = kinds.length === boxes ? '.items_center()' : '.items_baseline()';
    return {
      calls: (style) => `.flex()${nowrap ? '' : '.flex_wrap()'}${isMany ? middle : ''}${justify}${style}`,
    };
  }

  private isInline(given: Value, parent: StyledElement): 'text' | 'box' | 'block' {
    const value = bare(given);
    switch (value.kind) {
      case 'literal':
      case 'template':
        return 'text';
      case 'data':
        return value.shape.kind === 'element' ? 'block' : 'text';
      case 'and':
        return this.isInline(value.right, parent);
      case 'choose':
        return isNothing(value.yes) ? this.isInline(value.no, parent) : this.isInline(value.yes, parent);
      case 'match':
        return this.isInline(value.arms[0]?.value ?? NOTHING, parent);
      case 'list':
        return this.isInline(value.body, parent);
      case 'sequence':
        return value.items[0] ? this.isInline(value.items[0], parent) : 'text';
      case 'jsx':
      case 'created': {
        const adapted = this.converter.adapt(value);
        if (adapted.kind === 'component') return this.converter.convert(adapted.component, parent)?.inline ? 'box' : 'block';
        if (adapted.kind === 'tooltip') return this.isInline(adapted.child, parent);
        if (adapted.kind === 'values') return adapted.items[0] ? this.isInline(adapted.items[0], parent) : 'text';
        if (adapted.kind === 'slot') return 'block';
        const looks = this.looks(adapted.plan);
        const element = this.styled(adapted.plan, looks.always, parent);
        const display = this.converter.first.compute(element).style.get('display')?.value ?? 'inline';
        return display.startsWith('inline') ? 'box' : 'block';
      }
      default:
        return 'text';
    }
  }

  private childCalls(children: Value[], place: Place): string {
    return joinText(children).map((child) => this.childCall(child, place)).join('');
  }

  private childCall(given: Value, place: Place): string {
    const value = given.kind === 'named' && !isText(given) ? bare(given) : given;
    const inner = { parent: place.parent };
    switch (value.kind) {
      case 'literal':
        if (value.value === null || typeof value.value === 'boolean') return '';
        return `.child(${quoted(String(value.value))})`;
      case 'named':
      case 'template':
        return `.child(${this.text(value)})`;
      case 'data':
        if (this.isChildrenProp(value)) {
          this.takesChildren = true;
          this.childrenPlace ??= place.parent;
          return '.children(self.children)';
        }
        if (value.shape.kind === 'element') {
          const isItem = value.root.kind === 'item' && value.path.length === 0;
          return `.${isItem ? 'child' : 'children'}(${this.take(value, 'element')})`;
        }
        if (value.shape.optional) return this.when(value, () => `.child(${this.text(value)})`);
        return `.child(${this.text(value)})`;
      case 'jsx':
      case 'created': {
        const plain = this.plainText(value, inner.parent);
        if (plain) return this.childCalls(plain, place);
        return `.child(${this.node(value, inner)})`;
      }
      case 'and':
        return this.when(value.left, () => this.childCall(value.right, place));
      case 'choose':
        return this.chooseChild(value, place);
      case 'or':
        if (isText(value)) return `.child(${this.text(value)})`;
        return `.when_else(${this.flag(value.left)}, |this| this${this.childCall(value.left, place)}, |this| this${this.childCall(value.right, place)})`;
      case 'match':
      case 'compare':
      case 'not':
        return value.kind === 'match' ? `.child(${this.anyElement(value, inner)})` : '';
      case 'sequence':
      case 'array':
        return this.childCalls(value.items, place);
      case 'list':
        return this.listCall(value, place);
      case 'index':
        return `.child(${this.text(value)})`;
      default:
        this.converter.evaluator.skip('something drawn by a function', this.source.declaration);
        return '';
    }
  }

  private chooseChild(value: Extract<Value, { kind: 'choose' }>, place: Place): string {
    if (isText(value.yes) && isText(value.no)) return `.child(${this.text(value)})`;
    const test = this.flag(value.test);
    this.certain.push(test);
    const yes = this.childCall(value.yes, place);
    this.certain.pop();
    const no = this.childCall(value.no, place);
    if (yes === '' && no === '') return '';
    if (no === '') return this.when(value.test, () => yes);
    if (yes === '') return this.when(negate(value.test), () => no);
    return `.when_else(${test}, |this| this${yes}, |this| this${no})`;
  }

  private when(test: Value, calls: () => string): string {
    const code = this.flag(test);
    if (this.certain.includes(code)) return calls();
    this.certain.push(code);
    const inside = calls();
    this.certain.pop();
    return inside === '' ? '' : `.when(${code}, |this| this${inside})`;
  }

  private plainText(value: Value, parent: StyledElement): Value[] | undefined {
    if (value.kind !== 'jsx' && value.kind !== 'created') return undefined;
    const adapted = this.converter.adapt(value);
    if (adapted.kind === 'values') return adapted.items;
    if (adapted.kind !== 'plan') return undefined;
    const { plan } = adapted;
    if (plan.icon || plan.image || plan.tooltip || plan.events.size > 0 || plan.spread) return undefined;
    if (!plan.children.every(isText) || plan.children.length === 0) return undefined;
    const looks = this.looks(plan);
    if (looks.groups.length > 0 || looks.passed.length > 0) return undefined;
    const element = this.styled(plan, looks.always, parent);
    const changes = this.changes(element, plan);
    if (changes.size > 1) return undefined;
    return this.stateCalls(changes, element, value.node, false) === '' ? plan.children : undefined;
  }

  private listCall(value: Extract<Value, { kind: 'list' }>, place: Place): string {
    const isPlainRow = this.isSingle(value.body);
    const write = (owner: Owner) => {
      const rowPlace = { parent: place.parent, item: owner };
      return isPlainRow ? this.node(value.body, rowPlace) : this.optionalRow(value.body, rowPlace);
    };
    return `.children(${this.rows(value, write, isPlainRow)})`;
  }

  private rows(
    value: Extract<Value, { kind: 'list' }>,
    write: (owner: Owner) => string,
    isPlainRow: boolean,
  ): string {
    const name = value.source.path.at(-1) ?? value.source.root.name;
    const variable = this.itemVariable(value, name);
    const depth = this.open.length;
    const index = depth === 1 ? 'index' : `index_${depth}`;
    const owner: Owner = { depth, itemId: value.id, variable, index, usesIndex: false, fields: [] };
    this.open.push(owner);
    const body = write(owner);
    this.open.pop();

    const item = this.itemType(owner, name);
    const source = this.take(value.source, 'list', item);
    if (owner.fields.length === 0) {
      const count = source.replace(`${OPEN}T`, `${OPEN}R`);
      const name = owner.usesIndex ? index : '_';
      return `(0..${count}.len()).${isPlainRow ? 'map' : 'filter_map'}(|${name}| ${body})`;
    }
    const walk = owner.usesIndex ? `.into_iter().enumerate()` : '.into_iter()';
    const head = owner.usesIndex ? `|(${index}, ${variable})|` : `|${variable}|`;
    return `${source}${walk}.${isPlainRow ? 'map' : 'filter_map'}(${head} ${body})`;
  }

  private itemVariable(value: Extract<Value, { kind: 'list' }>, name: string): string {
    const call = value.node;
    const callback = ts.isCallExpression(call) ? call.arguments[0] : undefined;
    const parameter = callback && ts.isArrowFunction(callback) ? callback.parameters[0]?.name : undefined;
    if (parameter && ts.isIdentifier(parameter)) return snakeCase(parameter.text);
    return snakeCase(singular(name));
  }

  private optionalRow(value: Value, place: Place): string {
    if (value.kind === 'and') {
      return `if ${this.flag(value.left)} { ${this.optionalRow(value.right, place)} } else { None }`;
    }
    if (value.kind === 'choose') {
      return `if ${this.flag(value.test)} { ${this.optionalRow(value.yes, place)} } else { ${this.optionalRow(value.no, place)} }`;
    }
    if (isNothing(value)) return 'None';
    return `Some(${this.anyElement(value, place)})`;
  }

  private itemType(owner: Owner, name: string): ItemType {
    nameFields(owner.fields);
    const [only] = owner.fields;
    const isWhole = owner.fields.length === 1 && only?.data.root.kind === 'item' && only.data.path.length === 0;
    const whole = only && (typeOf(only) === 'element' ? 'AnyElement' : rustType(only));
    const plain = owner.fields.length === 0 ? 'SharedString' : isWhole ? whole : undefined;
    const base = `${pascalCase(this.source.name)}${pascalCase(singular(name))}`;
    const taken = new Set(this.items.map((item) => item.name));
    let unique = base;
    for (let number = 2; taken.has(unique); number += 1) unique = `${base}${number}`;
    const item = { name: unique, module: snakeCase(this.source.name), plain, fields: owner.fields };
    this.items.push(item);
    return item;
  }

  private anyElement(given: Value, place: Place): string {
    const value = isText(given) ? given : bare(given);
    switch (value.kind) {
      case 'jsx':
      case 'created':
        return `${this.node(value, place)}.into_any_element()`;
      case 'choose':
        return `if ${this.flag(value.test)} { ${this.anyElement(value.yes, place)} } else { ${this.anyElement(value.no, place)} }`;
      case 'and':
        return `if ${this.flag(value.left)} { ${this.anyElement(value.right, place)} } else { ${hidden()} }`;
      case 'or':
        if (isText(value)) break;
        return `if ${this.flag(value.left)} { ${this.anyElement(value.left, place)} } else { ${this.anyElement(value.right, place)} }`;
      case 'match': {
        if (value.subject.kind !== 'data') return hidden();
        const arms = value.arms.map((arm) => `${quoted(arm.literal)} => ${this.anyElement(arm.value, place)},`);
        return `match ${this.read(value.subject, 'text')}.as_ref() {\n${arms.join('\n')}\n_ => ${this.anyElement(value.otherwise, place)},\n}`;
      }
      case 'literal':
        if (isNothing(value) || value.value === true) return hidden();
        break;
    }
    const calls = this.childCall(value, place);
    return `div()${place.root ? ROOT_ID : ''}${calls}.into_any_element()`;
  }

  private component(
    source: ComponentSource,
    props: Map<string, Value>,
    children: Value[],
    place: Place,
  ): string {
    const child = this.converter.convert(source, place.parent);
    if (!child) return this.slot(source.name, this.source.declaration, place);
    const assigned: string[] = [];
    if (child.stateful) {
      this.statefulParts += 1;
      assigned.push(`id: ${this.childId(source.name, place)},`);
    }
    const rest = props.get('...');
    const given = (name: string): Value | undefined =>
      props.get(name) ?? (rest?.kind === 'rest' && rest.of.kind === 'object' ? rest.of.entries.get(name) : undefined);
    for (const field of child.fields) {
      const passedIn = substitute(field.data, (root) => {
        if (root.kind !== 'prop') return undefined;
        return given(root.name) ?? field.data.fallback ?? NOTHING;
      });
      const value = this.ownedByChild(passedIn, field, source.name);
      const code = this.assign(field, value, place);
      if (code !== undefined && code !== defaultOf(field)) assigned.push(`${field.name}: ${code},`);
    }
    const isComplete = assigned.length === child.fields.length + (child.stateful ? 1 : 0) && !child.takesChildren;
    const passed = children.length > 0 ? children : given('children') ? [given('children') as Value] : [];
    const withProps = (value: Value) =>
      substitute(value, (root) => (root.kind === 'prop' ? (given(root.name) ?? fallbackOf(value, root.name)) : undefined));
    const inner = child.childrenPlace ? this.settled(child.childrenPlace, withProps) : place.parent;
    const inside = child.takesChildren ? this.childCalls(passed, { parent: inner }) : '';
    if (assigned.length === 0) return `${child.name}::default()${inside}`;
    return `${child.name} {\n${assigned.join('\n')}\n${isComplete ? '' : '..Default::default()\n'}}${inside}`;
  }

  private settled(element: StyledElement, withProps: (value: Value) => Value): StyledElement {
    if (element.outside) return element;
    const parent = element.parent && this.settled(element.parent, withProps);
    const looks = this.converter.looks.get(element);
    if (!looks || looks.groups.length === 0) return { ...element, parent };
    const chosen = looks.groups.map(
      (group) => group.alternatives.find((entry) => knownAs(withProps(entry.test)))?.look ?? group.otherwise,
    );
    const look = join(looks.always, ...chosen);
    return { ...element, classes: look.classes, attributes: look.attributes, parent };
  }

  private ownedByChild(value: Value, field: Field, name: string): Value {
    if (value.kind !== 'data' || value.root.kind !== 'computed') return value;
    const { root } = value;
    if (typeOf(field) !== 'element' && !/ from use(State|Reducer)\(/.test(root.source)) return value;
    const key = [root.source, ...value.path].join('.');
    if (!this.claimed.has(key)) {
      this.claimed.add(key);
      return value;
    }
    const own = { ...value, root: { ...root, name: `${name}_${root.name}`, source: `${root.source} in <${name}>` } };
    return this.ownedByChild(own, field, name);
  }

  private childId(name: string, place: Place): string {
    if (place.root) return 'self.id';
    if (place.item) {
      place.item.usesIndex = true;
      return `format!("${kebabCase(name)}-{}", ${place.item.index}).into()`;
    }
    return `${quoted(this.uniqueId(name))}.into()`;
  }

  private assign(field: Field, value: Value, place: Place): string | undefined {
    if (value.kind === 'literal' && value.value === null) return undefined;
    switch (typeOf(field)) {
      case 'text': {
        const text = value.kind === 'literal' ? `${quoted(String(value.value))}.into()` : this.shared(value);
        return text === '"".into()' ? undefined : text;
      }
      case 'number':
        return this.number(value);
      case 'flag': {
        const flag = this.flag(value);
        return flag === 'false' && defaultOf(field) === undefined ? undefined : flag;
      }
      case 'icon':
        return `${this.icon(value)}.into()`.replace(/(?<!")\.into\(\)$/, '');
      case 'action': {
        const code = this.action(value);
        return code === 'Action::default()' ? undefined : code;
      }
      case 'element':
        if (value.kind === 'data') return this.take(value, 'element');
        return `Some(${this.anyElement(value, { parent: place.parent })})`;
      case 'style':
        return this.styleValue(value);
      case 'list':
        if (value.kind === 'data') return this.take(value, 'list', field.item);
        return value.kind === 'array' ? this.listOfElements(value.items, field, place) : undefined;
    }
  }

  private listOfElements(items: Value[], field: Field, place: Place): string | undefined {
    if (field.item?.plain !== 'AnyElement') {
      this.converter.evaluator.skip(`a fixed list passed as ${field.name}`, this.source.declaration);
      return undefined;
    }
    const steps = items.map((item) => {
      const tests: string[] = [];
      let inner = bare(item);
      while (inner.kind === 'and') {
        tests.push(this.flag(inner.left));
        inner = bare(inner.right);
      }
      const add = `items.push(${this.anyElement(inner, { parent: place.parent })});`;
      return tests.length === 0 ? add : `if ${tests.join(' && ')} { ${add} }`;
    });
    return `{\nlet mut items: Vec<AnyElement> = Vec::new();\n${steps.join('\n')}\nitems\n}`;
  }

  private passedStyle(value: Value): string {
    if (value.kind !== 'data') return '';
    return `.map(|mut this| {\nthis.style().refine(&${this.read(value, 'style')});\nthis\n})`;
  }

  private styleValue(value: Value): string | undefined {
    if (value.kind === 'data') return this.take(value, 'style');
    const looks = this.looks({
      tag: 'div',
      classes: [value],
      attributes: new Map(),
      inline: {},
      children: [],
      events: new Map(),
    });
    const element = { tag: 'unknown', classes: looks.always.classes, attributes: {}, parent: this.converter.outside };
    const style = this.themed((cascade) => cascade.compute(element));
    const empty = this.themed((cascade) => cascade.compute({ ...element, classes: [] }));
    const calls = this.printed(difference(empty, style), element, this.source.declaration, true);
    return calls === '' ? undefined : `StyleRefinement::default()${calls}`;
  }

  private eventCalls(plan: Plan, node: ts.Node): string {
    let calls = '';
    const click = plan.events.get('onClick');
    if (click && !isNothing(click)) {
      const { target, stops } = this.actionTarget(click);
      if (target) calls += `.on_click(${this.take(target, 'action')}.${stops ? 'on_click_only' : 'on_click'}())`;
      else if (click.kind !== 'function') calls += `.on_click(${this.action(click)}.on_click())`;
    }
    const menu = plan.events.get('onContextMenu');
    if (menu && !isNothing(menu)) {
      const { target } = this.actionTarget(menu);
      if (target) calls += `.on_mouse_down(MouseButton::Right, ${this.take(target, 'action')}.on_mouse_down())`;
    }
    if (plan.tooltip && !isNothing(plan.tooltip)) calls += this.tooltipCall(plan.tooltip);
    this.reportEvents(node);
    return calls;
  }

  private tooltipCall(value: Value): string {
    const hintCall = () => `.tooltip(hint(${this.shared(value)}))`;
    if (value.kind === 'named') return this.when(value, hintCall);
    if (value.kind === 'choose') {
      if (isNothing(value.no)) return this.when(value.test, () => this.tooltipCall(value.yes));
      if (isNothing(value.yes)) return this.when(negate(value.test), () => this.tooltipCall(value.no));
    }
    if (value.kind === 'data') return this.when(value, hintCall);
    return `.tooltip(hint(${this.text(value)}))`;
  }

  private reportEvents(node: ts.Node): void {
    if (!ts.isJsxElement(node) && !ts.isJsxSelfClosingElement(node)) return;
    const opening = ts.isJsxElement(node) ? node.openingElement : node;
    for (const attribute of opening.attributes.properties) {
      const name = attribute.name?.getText() ?? '';
      if (/^on[A-Z]/.test(name) && name !== 'onClick' && name !== 'onContextMenu') {
        this.converter.evaluator.skip(`${name} on <${opening.tagName.getText()}>`, attribute);
      }
    }
  }

  private actionTarget(given: Value): { target: Data | undefined; stops: boolean } {
    const value = bare(given);
    if (value.kind === 'data') return { target: value, stops: false };
    if (value.kind !== 'function') return { target: undefined, stops: false };
    const { node, scope, name } = value;
    const content = 'body' in node ? node.body : undefined;
    if (!content) return { target: undefined, stops: false };
    const written = content.getText();
    const stops = /\.stopPropagation\(\)/.test(written);
    const steps = ts.isBlock(content)
      ? content.statements.filter((step) => !/^\s*\w+\.(stopPropagation|preventDefault)\(\);?$/.test(step.getText()))
      : [content];
    if (steps.length === 0) return { target: undefined, stops };
    const only = steps.length === 1 ? callOf(steps[0] as ts.Node) : undefined;
    const direct = only && this.directCall(only, scope);
    if (direct) return { target: direct, stops };
    const title = name ?? (only ? calleeName(only) : undefined) ?? 'run';
    const source = steps.map((step) => step.getText().replace(/\s+/g, ' ')).join(' ');
    return {
      stops,
      target: {
        kind: 'data',
        root: { kind: 'computed', name: title, source },
        path: [],
        shape: { kind: 'action' },
        inputs: this.converter.evaluator.inputs(content, scope),
      },
    };
  }

  private directCall(call: ts.CallExpression, scope: Scope): Data | undefined {
    const target = this.converter.evaluator.evaluate(call.expression, scope);
    if (target.kind === 'function' && call.arguments.length === 0) return this.actionTarget(target).target;
    if (target.kind !== 'data' || target.root.kind !== 'prop') return undefined;
    return call.arguments.length === 0 ? asAction(target) : undefined;
  }

  private action(value: Value): string {
    if (value.kind === 'choose') {
      return `if ${this.flag(value.test)} { ${this.action(value.yes)} } else { ${this.action(value.no)} }`;
    }
    const { target } = this.actionTarget(value);
    return target ? this.take(target, 'action') : 'Action::default()';
  }

  private icon(value: Value): string {
    switch (value.kind) {
      case 'external': {
        const found = this.converter.useIcon(value.module, value.name);
        return quoted(found?.path ?? '');
      }
      case 'data':
        return this.take(value, 'icon');
      case 'choose':
        return `if ${this.flag(value.test)} { ${this.sharedIcon(value.yes)} } else { ${this.sharedIcon(value.no)} }`;
      case 'or':
        return `if ${this.flag(value.left)} { ${this.sharedIcon(value.left)} } else { ${this.sharedIcon(value.right)} }`;
      case 'match': {
        if (value.subject.kind !== 'data') return '""';
        const arms = value.arms.map((arm) => `${quoted(arm.literal)} => ${this.sharedIcon(arm.value)},`);
        return `match ${this.read(value.subject, 'text')}.as_ref() {\n${arms.join('\n')}\n_ => ${this.sharedIcon(value.otherwise)},\n}`;
      }
      default:
        return '""';
    }
  }

  private sharedIcon(value: Value): string {
    const code = this.icon(value);
    return code.startsWith('"') ? `SharedString::from(${code})` : code;
  }

  private text(value: Value): string {
    if (value.kind === 'literal') return quoted(literalText(value) ?? '');
    if (value.kind === 'template') {
      const [whole] = value.parts;
      if (whole && value.parts.length === 1) return this.text(whole);
      const pattern = value.parts
        .map((part) => (part.kind === 'literal' ? escapeBraces(literalText(part) ?? '') : '{}'))
        .join('');
      const inputs = value.parts
        .filter((part) => part.kind !== 'literal')
        .map((part) => (part.kind === 'data' ? this.read(part, 'text') : this.shared(part)));
      return inputs.length === 0 ? quoted(pattern) : `format!(${quoted(pattern)}, ${inputs.join(', ')})`;
    }
    return this.shared(value);
  }

  private shared(value: Value): string {
    switch (value.kind) {
      case 'named': {
        const name = this.letName(value, true);
        return name ? `${OPEN}L${name}${CLOSE}` : this.shared(value.value);
      }
      case 'literal':
        return `SharedString::from(${quoted(literalText(value) ?? '')})`;
      case 'template':
        return `SharedString::from(${this.text(value)})`;
      case 'data':
        return this.take(value, 'text');
      case 'choose':
        return `if ${this.flag(value.test)} { ${this.shared(value.yes)} } else { ${this.shared(value.no)} }`;
      case 'and':
        return `if ${this.flag(value.left)} { ${this.shared(value.right)} } else { SharedString::default() }`;
      case 'or':
        return `if ${this.flag(value.left)} { ${this.shared(value.left)} } else { ${this.shared(value.right)} }`;
      case 'match': {
        if (value.subject.kind !== 'data') return 'SharedString::default()';
        const arms = value.arms.map((arm) => `${quoted(arm.literal)} => ${this.shared(arm.value)},`);
        return `match ${this.read(value.subject, 'text')}.as_ref() {\n${arms.join('\n')}\n_ => ${this.shared(value.otherwise)},\n}`;
      }
      case 'index': {
        const owner = this.open.find((entry) => entry.itemId === value.id);
        if (!owner) return 'SharedString::default()';
        owner.usesIndex = true;
        return `SharedString::from(${owner.index}.to_string())`;
      }
      default:
        return 'SharedString::default()';
    }
  }

  private number(given: Value): string {
    const value = bare(given);
    if (value.kind === 'literal') return decimal(Number(value.value));
    if (value.kind === 'data') return this.take(value, 'number');
    if (value.kind === 'choose') {
      return `if ${this.flag(value.test)} { ${this.number(value.yes)} } else { ${this.number(value.no)} }`;
    }
    if (value.kind === 'or') return this.number(value.left);
    if (value.kind === 'index') {
      const owner = this.open.find((entry) => entry.itemId === value.id);
      if (!owner) return '0.';
      owner.usesIndex = true;
      return `${owner.index} as f32`;
    }
    return '0.';
  }

  private flag(value: Value): string {
    switch (value.kind) {
      case 'literal':
        return value.value ? 'true' : 'false';
      case 'not': {
        const inner = this.flag(value.value);
        if (/^\u0001F[^\u0002]+\u0002$/.test(inner)) return inner.replace(`${OPEN}F`, `${OPEN}G`);
        return /^[\w.]+$|^\u0001[^\u0002]+\u0002$/.test(inner) ? `!${inner}` : `!(${inner})`;
      }
      case 'and':
      case 'or': {
        const operator = value.kind === 'and' ? '&&' : '||';
        return `${this.grouped(value.left, operator)} ${operator} ${this.grouped(value.right, operator)}`;
      }
      case 'compare':
        return this.comparison(value);
      case 'named': {
        if (!producesText(value.value)) return this.letName(value, false) ?? this.grouped(value.value, '');
        const name = this.letName(value, true);
        return name ? `!${name}.is_empty()` : this.flag(value.value);
      }
      case 'template':
        return 'true';
      case 'choose': {
        const test = this.flag(value.test);
        const yes = this.flag(value.yes);
        const no = this.flag(value.no);
        if (yes === no) return yes;
        if (yes === 'true' && no === 'false') return test;
        if (yes === 'false' && no === 'true') return this.flag(negate(value.test));
        if (no === 'false') return `${this.grouped(value.test, '&&')} && ${this.grouped(value.yes, '&&')}`;
        if (yes === 'true') return `${this.grouped(value.test, '||')} || ${this.grouped(value.no, '||')}`;
        return `(${test} && ${this.grouped(value.yes, '&&')}) || (${this.grouped(negate(value.test), '&&')} && ${this.grouped(value.no, '&&')})`;
      }
      case 'data':
        return this.place('F', value, 'flag');
      case 'match': {
        if (value.subject.kind !== 'data') return 'false';
        const truthy = value.arms.filter((arm) => !isNothing(arm.value)).map((arm) => quoted(arm.literal));
        return truthy.length === 0 ? 'false' : `matches!(${this.read(value.subject, 'text')}.as_ref(), ${truthy.join(' | ')})`;
      }
      case 'index': {
        const owner = this.open.find((entry) => entry.itemId === value.id);
        if (owner) owner.usesIndex = true;
        return owner ? `${owner.index} > 0` : 'false';
      }
      default:
        return 'true';
    }
  }

  private grouped(value: Value, operator: string): string {
    const code = this.flag(value);
    const isMixed = /&&|\|\||^if /.test(code) && !(value.kind === 'and' && operator === '&&') && !(value.kind === 'or' && operator === '||');
    return isMixed ? `(${code})` : code;
  }

  private comparison(value: Extract<Value, { kind: 'compare' }>): string {
    const { left, right, operator } = value;
    if (right.kind === 'literal' && (right.value === null || typeof right.value === 'boolean')) {
      const wantsTrue = (right.value === true) === (operator === '==');
      return this.flag(wantsTrue ? left : negate(left));
    }
    if (left.kind === 'literal' && right.kind !== 'literal') {
      const flipped: Record<string, string> = { '<': '>', '>': '<', '<=': '>=', '>=': '<=' };
      return this.comparison({ kind: 'compare', operator: flipped[operator] ?? operator, left: right, right: left });
    }
    if (left.kind === 'index' && right.kind === 'literal') {
      const owner = this.open.find((entry) => entry.itemId === left.id);
      if (!owner) return 'false';
      owner.usesIndex = true;
      return `${owner.index} ${operator} ${Number(right.value)}`;
    }
    const isNumeric = typeof (right.kind === 'literal' ? right.value : undefined) === 'number' || !['==', '!='].includes(operator);
    if (isNumeric) return `${this.number(left)} ${operator} ${this.number(right)}`;
    const side = (part: Value) => {
      if (part.kind === 'literal') return quoted(literalText(part) ?? '');
      return part.kind === 'data' ? this.read(part, 'text') : this.shared(part);
    };
    return `${side(left)} ${operator} ${side(right)}`;
  }

  private isChildrenProp(value: Data): boolean {
    return value.root.kind === 'prop' && value.root.name === 'children' && value.path.length === 0;
  }

  private take(data: Data, want: Want, item?: ItemType): string {
    return this.place(want === 'text' ? 'S' : 'T', data, want, item);
  }

  private read(data: Data, want: Want): string {
    return this.place('R', data, want);
  }

  private place(use: 'T' | 'S' | 'R' | 'F', data: Data, want: Want, item?: ItemType): string {
    if (this.isChildrenProp(data)) {
      this.takesChildren = true;
      return use === 'F' ? '!self.children.is_empty()' : 'self.children';
    }
    const owner = this.ownerOf(data);
    const asPart = (kind: Want) => kind === 'element' || kind === 'list';
    const same = owner.fields.filter((entry) => sameData(entry, data));
    let field = same.find((entry) => want === 'flag' || [...entry.wants].some(asPart) === asPart(want));
    if (!field) {
      field = { id: this.everyField.length, name: '', data, wants: new Set(), owner };
      this.everyField.push(field);
      owner.fields.push(field);
    }
    if (want !== 'flag' || !['text', 'number', 'element', 'action'].includes(data.shape.kind)) field.wants.add(want);
    if (want === 'flag' && data.shape.kind === 'element') field.wants.add('element');
    if (want === 'flag' && data.shape.kind === 'action') field.wants.add('action');
    if (item) field.item = item;
    return `${OPEN}${use}${field.id}@${this.open.length - 1}${CLOSE}`;
  }

  private ownerOf(data: Data): Owner {
    let best = this.owner;
    const visit = (part: Data) => {
      if (part.root.kind === 'item') {
        const id = part.root.id;
        const owner = this.open.find((entry) => entry.itemId === id);
        if (owner && owner.depth > best.depth) best = owner;
      }
      part.inputs.forEach(visit);
    };
    visit(data);
    return best;
  }

  private finish(code: string): string {
    const pattern = /\u0001([TSRFG])(\d+)@(\d+)\u0002/g;
    const counts = new Map<number, number>();
    for (const [, , id] of code.matchAll(pattern)) counts.set(Number(id), (counts.get(Number(id)) ?? 0) + 1);
    return code.replace(pattern, (_, use: string, id: string, depth: string) => {
      const field = this.everyField[Number(id)] as Field;
      const { owner } = field;
      const isWhole = owner.itemId !== undefined && owner.fields.length === 1 && field.data.path.length === 0 && field.data.root.kind === 'item';
      const at = isWhole ? owner.variable : field.lengthOf ? field.name : `${owner.variable}.${field.name}`;
      const type = typeOf(field);
      if (use === 'R') return at;
      if (use === 'F') return presence(at, type);
      if (use === 'G') return absence(at, type);
      if (use === 'S' && (type === 'number' || type === 'flag')) return `SharedString::from(${at}.to_string())`;
      if (type === 'number') return at;
      if (type === 'flag' || type === 'element') return at;
      if (rustType(field) === 'Vec<AnyElement>') return at;
      const isShared = (counts.get(Number(id)) ?? 0) > 1 || Number(depth) > owner.depth;
      return isShared ? `${at}.clone()` : at;
    });
  }
}

function fallbackOf(value: Value, name: string): Value | undefined {
  return leaves(value).find((leaf) => leaf.root.kind === 'prop' && leaf.root.name === name)?.fallback;
}

function asAction(value: Value): Data {
  const data = value as Data;
  return { ...data, shape: { ...data.shape, kind: 'action' } };
}

function presence(at: string, type: Want): string {
  switch (type) {
    case 'flag':
      return at;
    case 'number':
      return `${at} != 0.`;
    case 'element':
      return `${at}.is_some()`;
    case 'action':
      return `${at}.is_set()`;
    case 'style':
      return 'true';
    default:
      return `!${at}.is_empty()`;
  }
}

function absence(at: string, type: Want): string {
  if (type === 'number') return `${at} == 0.`;
  if (type === 'element') return `${at}.is_none()`;
  const present = presence(at, type);
  return present.startsWith('!') ? present.slice(1) : `!${present}`;
}

function callOf(node: ts.Node): ts.CallExpression | undefined {
  if (ts.isExpressionStatement(node) || ts.isReturnStatement(node)) return node.expression && callOf(node.expression);
  if (ts.isVoidExpression(node) || ts.isAwaitExpression(node) || ts.isParenthesizedExpression(node)) return callOf(node.expression);
  return ts.isCallExpression(node) ? node : undefined;
}

function isText(value: Value): boolean {
  switch (value.kind) {
    case 'literal':
      return typeof value.value === 'string' || typeof value.value === 'number';
    case 'template':
    case 'index':
      return true;
    case 'named':
      return isText(value.value);
    case 'data':
      return !['element', 'list'].includes(value.shape.kind) && !(value.root.kind === 'prop' && value.root.name === 'children');
    case 'choose':
      return isText(value.yes) && isText(value.no);
    case 'or':
      return isText(value.left) && isText(value.right);
    default:
      return false;
  }
}

function producesText(value: Value): boolean {
  if (value.kind === 'choose') {
    return [value.yes, value.no].every((side) => isNothing(side) || producesText(side)) && !(isNothing(value.yes) && isNothing(value.no));
  }
  if (value.kind === 'data') return value.shape.kind === 'text';
  if (value.kind === 'named') return producesText(value.value);
  return isText(value);
}

function joinText(children: Value[]): Value[] {
  const flat = children.flatMap((child) => (child.kind === 'sequence' || child.kind === 'array' ? child.items : [child]));
  const result: Value[] = [];
  for (const child of flat) {
    const previous = result.at(-1);
    const canJoin = (value: Value) => isText(value) && !(value.kind === 'data' && value.shape.optional);
    if (previous && canJoin(previous) && canJoin(child)) {
      const parts = previous.kind === 'template' ? previous.parts : [previous];
      result[result.length - 1] = { kind: 'template', parts: [...parts, child] };
    } else if (!isNothing(child)) result.push(child);
  }
  return result;
}

function hidden(): string {
  return 'div().hidden().into_any_element()';
}

function escapeBraces(text: string): string {
  return text.replaceAll('{', '{{').replaceAll('}', '}}');
}

function singular(name: string): string {
  if (/ies$/.test(name)) return name.replace(/ies$/, 'y');
  return /[^s]s$/.test(name) ? name.slice(0, -1) : `${name}Item`;
}

function printItem(item: ItemType): string {
  const copies = item.fields.every((field) => typeOf(field) !== 'element');
  const lines = item.fields.map((field) => `pub ${field.name}: ${rustType(field)},`);
  return `#[derive(${copies ? 'Clone, ' : ''}Default)]\npub struct ${item.name} {\n${lines.join('\n')}\n}`;
}

function signatureOf(values: Map<string, { value: string }> | undefined): string {
  return values ? [...values].map(([mode, entry]) => `${mode}=${entry.value}`).join() : '';
}

function signature(style: ThemedStyle | undefined): string {
  return style ? [...style].map(([property, values]) => `${property}:${signatureOf(values)}`).join(';') : '';
}

function difference(from: ThemedStyle, to: ThemedStyle): ThemedStyle {
  return new Map([...to].filter(([property, values]) => signatureOf(values) !== signatureOf(from.get(property))));
}

function withWholeBorder(part: ThemedStyle, whole: ThemedStyle): ThemedStyle {
  if (![...part.keys()].some((property) => /^border-\w+-(width|style)$/.test(property))) return part;
  const border = [...whole].filter(([property]) => /^border-\w+-(width|style|color)$/.test(property));
  return new Map([...part, ...border]);
}

function without(style: ThemedStyle, moved: ReadonlySet<string>): ThemedStyle {
  return new Map([...style].filter(([property]) => !moved.has(property)));
}

