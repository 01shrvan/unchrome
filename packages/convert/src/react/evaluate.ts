import ts from 'typescript';

import { callLibrary } from '../libraries/functions.ts';
import { containsJsx, type Project } from './project.ts';
import { Scope } from './scope.ts';
import {
  choose,
  type ComponentSource,
  type Data,
  leaves,
  literal,
  member,
  negate,
  NOTHING,
  type Shape,
  typeName,
  type Value,
} from './values.ts';

export interface Skipped {
  what: string;
  file: string;
  line: number;
}

export class Evaluator {
  readonly project: Project;
  readonly skipped: Skipped[] = [];
  translated = 0;
  private nextItem = 1;
  private readonly guards: Value[] = [];
  private readonly constants = new Map<ts.Symbol, Value>();
  private readonly busy = new Set<ts.Node>();

  constructor(project: Project) {
    this.project = project;
  }

  skip(what: string, node: ts.Node): void {
    const file = node.getSourceFile();
    const line = file.getLineAndCharacterOfPosition(node.getStart(file)).line + 1;
    const entry = { what, file: this.project.relative(file), line };
    const known = this.skipped.some(
      (other) => other.what === what && other.file === entry.file && other.line === line,
    );
    if (!known) this.skipped.push(entry);
  }

  component(source: ComponentSource): Value {
    const scope = new Scope();
    const [parameter] = source.declaration.parameters;
    if (parameter) this.bindProps(parameter, scope);
    return this.body(source.declaration, scope);
  }

  evaluate(node: ts.Expression, scope: Scope): Value {
    if (
      ts.isParenthesizedExpression(node) ||
      ts.isAsExpression(node) ||
      ts.isSatisfiesExpression(node) ||
      ts.isNonNullExpression(node) ||
      ts.isAwaitExpression(node)
    ) {
      return this.evaluate(node.expression, scope);
    }
    if (ts.isStringLiteralLike(node)) return literal(node.text);
    if (ts.isNumericLiteral(node)) return literal(Number(node.text));
    if (node.kind === ts.SyntaxKind.TrueKeyword) return literal(true);
    if (node.kind === ts.SyntaxKind.FalseKeyword) return literal(false);
    if (node.kind === ts.SyntaxKind.NullKeyword) return NOTHING;
    if (ts.isVoidExpression(node)) return NOTHING;
    if (ts.isIdentifier(node)) return this.identifier(node, scope);
    if (ts.isPropertyAccessExpression(node)) return this.property(node, scope);
    if (ts.isElementAccessExpression(node)) return this.element(node, scope);
    if (ts.isTemplateExpression(node)) {
      const parts: Value[] = [literal(node.head.text)];
      for (const span of node.templateSpans) {
        parts.push(this.evaluate(span.expression, scope), literal(span.literal.text));
      }
      return { kind: 'template', parts: parts.filter((part) => part.kind !== 'literal' || part.value !== '') };
    }
    if (ts.isConditionalExpression(node)) {
      return choose(
        this.evaluate(node.condition, scope),
        this.evaluate(node.whenTrue, scope),
        this.evaluate(node.whenFalse, scope),
      );
    }
    if (ts.isPrefixUnaryExpression(node)) return this.prefix(node, scope);
    if (ts.isBinaryExpression(node)) return this.binary(node, scope);
    if (ts.isObjectLiteralExpression(node)) return this.object(node, scope);
    if (ts.isArrayLiteralExpression(node)) return this.array(node, scope);
    if (ts.isArrowFunction(node) || ts.isFunctionExpression(node)) return { kind: 'function', node, scope };
    if (ts.isJsxElement(node) || ts.isJsxSelfClosingElement(node)) return { kind: 'jsx', node, scope };
    if (ts.isJsxFragment(node)) return { kind: 'sequence', items: this.children(node.children, scope) };
    if (ts.isCallExpression(node)) return this.call(node, scope);
    if (ts.isTypeOfExpression(node)) return this.typeOf(node, scope);
    return this.unknown(node, scope);
  }

  children(nodes: readonly ts.JsxChild[], scope: Scope): Value[] {
    const values: Value[] = [];
    for (const node of nodes) {
      if (ts.isJsxText(node)) {
        const text = visibleText(node.text);
        if (text !== '') values.push(literal(text));
      } else if (ts.isJsxExpression(node)) {
        if (node.expression) values.push(this.evaluate(node.expression, scope));
      } else {
        values.push(this.evaluate(node, scope));
      }
    }
    return values;
  }

  attributes(node: ts.JsxElement | ts.JsxSelfClosingElement, scope: Scope): Map<string, Value> {
    const opening = ts.isJsxElement(node) ? node.openingElement : node;
    const values = new Map<string, Value>();
    for (const attribute of opening.attributes.properties) {
      if (ts.isJsxSpreadAttribute(attribute)) {
        const spread = this.evaluate(attribute.expression, scope);
        if (spread.kind === 'object') {
          for (const [name, value] of spread.entries) values.set(name, value);
        } else {
          values.set('...', spread);
        }
        continue;
      }
      const name = attribute.name.getText();
      const initializer = attribute.initializer;
      if (!initializer) values.set(name, literal(true));
      else if (ts.isStringLiteral(initializer)) values.set(name, literal(initializer.text));
      else if (ts.isJsxExpression(initializer)) {
        values.set(name, initializer.expression ? this.evaluate(initializer.expression, scope) : NOTHING);
      } else values.set(name, this.evaluate(initializer, scope));
    }
    return values;
  }

  tag(node: ts.JsxElement | ts.JsxSelfClosingElement, scope: Scope): Value {
    const name = (ts.isJsxElement(node) ? node.openingElement : node).tagName;
    if (ts.isIdentifier(name) && /^[a-z]/.test(name.text)) return literal(name.text);
    return this.evaluate(name as ts.Expression, scope);
  }

  body(node: ts.FunctionLikeDeclaration, outer: Scope): Value {
    const content = 'body' in node ? node.body : undefined;
    if (!content) return NOTHING;
    if (!ts.isBlock(content)) return this.evaluate(content as ts.Expression, outer);
    return this.statements(content.statements, 0, new Scope(outer)) ?? NOTHING;
  }

  apply(value: Value, inputs: Value[]): Value | undefined {
    if (value.kind !== 'function') return undefined;
    const scope = new Scope(value.scope);
    value.node.parameters.forEach((parameter, index) => {
      if (parameter.dotDotDotToken && ts.isIdentifier(parameter.name)) {
        scope.set(parameter.name.text, { kind: 'array', items: inputs.slice(index) });
      } else {
        this.bind(parameter.name, inputs[index] ?? NOTHING, scope, parameter.initializer);
      }
    });
    return this.body(value.node, scope);
  }

  list(source: Value, callback: Value, node: ts.Node): Value {
    if (source.kind === 'array') {
      return {
        kind: 'sequence',
        items: source.items.map((item, index) => this.apply(callback, [item, literal(index)]) ?? NOTHING),
      };
    }
    const data = leaves(source)[0];
    if (source.kind !== 'data' || !data || callback.kind !== 'function') return this.unknown(node, new Scope());
    const id = this.nextItem;
    this.nextItem += 1;
    const [parameter] = callback.node.parameters;
    const known: Shape = parameter ? this.project.shapeOf(parameter.name) : { kind: 'unknown' };
    const shape: Shape = source.shape.of ? { kind: source.shape.of } : known;
    const name = parameter && ts.isIdentifier(parameter.name) ? parameter.name.text : 'item';
    const item: Data = { kind: 'data', root: { kind: 'item', name, id }, path: [], shape, inputs: [] };
    const body = this.apply(callback, [item, { kind: 'index', id }]) ?? NOTHING;
    return { kind: 'list', source, id, body, node };
  }

  unknown(node: ts.Node, scope: Scope, name = nameFor(node)): Data {
    return {
      kind: 'data',
      root: { kind: 'computed', name, source: node.getText().replace(/\s+/g, ' ') },
      path: [],
      shape: this.project.shapeOf(node),
      inputs: this.inputs(node, scope),
    };
  }

  inputs(node: ts.Node, scope: Scope): Data[] {
    const found = new Map<string, Data>();
    const visit = (child: ts.Node) => {
      if (ts.isPropertyAccessExpression(child)) {
        visit(child.expression);
        return;
      }
      if (ts.isIdentifier(child)) {
        const value = scope.get(child.text);
        for (const leaf of value ? leaves(value) : []) found.set(JSON.stringify([leaf.root, leaf.path]), leaf);
        return;
      }
      ts.forEachChild(child, visit);
    };
    visit(node);
    return [...found.values()];
  }

  private bindProps(parameter: ts.ParameterDeclaration, scope: Scope): void {
    if (ts.isIdentifier(parameter.name)) {
      const entries: Value = {
        kind: 'rest',
        of: { kind: 'object', entries: new PropEntries(this.project, parameter.name) },
      };
      scope.set(parameter.name.text, entries);
      return;
    }
    if (!ts.isObjectBindingPattern(parameter.name)) return;
    const pattern = parameter.name;
    const entries = new PropEntries(this.project, pattern);
    for (const element of pattern.elements) {
      if (element.dotDotDotToken) {
        this.bind(element.name, { kind: 'rest', of: { kind: 'object', entries } }, scope);
        continue;
      }
      const key = (element.propertyName ?? element.name).getText();
      const value = entries.get(key);
      const fallback = element.initializer && this.evaluate(element.initializer, scope);
      const withFallback = value?.kind === 'data' ? { ...value, fallback } : value;
      this.bind(element.name, withFallback ?? NOTHING, scope);
    }
  }

  private bind(name: ts.BindingName, value: Value, scope: Scope, initializer?: ts.Expression): void {
    if (ts.isIdentifier(name)) {
      const isMissing = value.kind === 'literal' && value.value === null;
      scope.set(name.text, isMissing && initializer ? this.evaluate(initializer, scope) : value);
      return;
    }
    for (const [index, element] of name.elements.entries()) {
      if (ts.isOmittedExpression(element)) continue;
      if (ts.isArrayBindingPattern(name)) {
        this.bind(element.name, this.position(value, index, element), scope, element.initializer);
        continue;
      }
      if (element.dotDotDotToken) {
        this.bind(element.name, { kind: 'rest', of: value }, scope);
        continue;
      }
      const key = (element.propertyName ?? element.name).getText();
      const part = member(value, key, this.project.shapeOf(element.name));
      this.bind(element.name, part, scope, element.initializer);
    }
  }

  private position(value: Value, index: number, element: ts.BindingElement): Value {
    if (value.kind !== 'data') return member(value, String(index), { kind: 'unknown' });
    const name = element.name.getText();
    const shape = this.project.shapeOf(element.name);
    const isSetter = index === 1 && /^set[A-Z]/.test(name);
    const source = value.root.kind === 'computed' ? value.root.source : value.root.name;
    return {
      kind: 'data',
      root: { kind: 'computed', name, source: `${name} from ${source}` },
      path: [],
      shape: isSetter ? { kind: 'action' } : shape,
      inputs: value.inputs,
    };
  }

  private statements(
    nodes: readonly ts.Statement[],
    start: number,
    scope: Scope,
  ): Value | undefined {
    for (let index = start; index < nodes.length; index += 1) {
      const node = nodes[index] as ts.Statement;
      if (ts.isVariableStatement(node)) {
        for (const declaration of node.declarationList.declarations) this.bindVariable(declaration, scope);
      } else if (ts.isFunctionDeclaration(node) && node.name) {
        scope.set(node.name.text, { kind: 'function', name: node.name.text, node, scope });
      } else if (ts.isReturnStatement(node)) {
        return node.expression ? this.evaluate(node.expression, scope) : NOTHING;
      } else if (ts.isIfStatement(node)) {
        const test = this.evaluate(node.expression, scope);
        const yes = this.branch(node.thenStatement, scope, test);
        const no = node.elseStatement && this.branch(node.elseStatement, scope, negate(test));
        if (yes === undefined && no === undefined) continue;
        const rest = () => this.statements(nodes, index + 1, scope) ?? NOTHING;
        return choose(test, yes ?? rest(), no ?? rest());
      } else if (ts.isSwitchStatement(node)) {
        const result = this.switch(node, scope, () => this.statements(nodes, index + 1, scope) ?? NOTHING);
        if (result) return result;
      } else if (ts.isExpressionStatement(node)) {
        if (!this.push(node.expression, scope)) this.effect(node.expression, scope);
      }
    }
    return undefined;
  }

  private branch(node: ts.Statement, scope: Scope, guard: Value): Value | undefined {
    this.guards.push(guard);
    const value = this.statements(ts.isBlock(node) ? node.statements : [node], 0, new Scope(scope));
    this.guards.pop();
    return value;
  }

  private push(node: ts.Expression, scope: Scope): boolean {
    if (!ts.isCallExpression(node) || calleeName(node) !== 'push') return false;
    const owner = ts.isPropertyAccessExpression(node.expression) ? node.expression.expression : undefined;
    const list = owner && ts.isIdentifier(owner) ? scope.get(owner.text) : undefined;
    if (list?.kind !== 'array') return false;
    for (const argument of node.arguments) {
      if (ts.isSpreadElement(argument)) {
        const spread = this.evaluate(argument.expression, scope);
        if (spread.kind !== 'array' && spread.kind !== 'list') {
          this.skip(`items added by ${argument.expression.getText().split('(')[0]}`, argument);
          continue;
        }
        list.items.push(...(spread.kind === 'array' ? spread.items : [spread]));
        continue;
      }
      const item = this.evaluate(argument, scope);
      list.items.push(this.guards.reduceRight<Value>((inner, guard) => ({ kind: 'and', left: guard, right: inner }), item));
    }
    return true;
  }

  private switch(node: ts.SwitchStatement, scope: Scope, rest: () => Value): Value | undefined {
    const arms: { literal: string; value: Value }[] = [];
    let otherwise: Value | undefined;
    let waiting: string[] = [];
    for (const clause of node.caseBlock.clauses) {
      if (ts.isCaseClause(clause)) {
        const label = this.evaluate(clause.expression, scope);
        if (label.kind !== 'literal') return undefined;
        waiting.push(String(label.value));
      }
      const value = this.statements(clause.statements, 0, new Scope(scope));
      if (value === undefined) {
        if (clause.statements.length > 0) return undefined;
        continue;
      }
      if (ts.isDefaultClause(clause)) otherwise = value;
      for (const label of waiting) arms.push({ literal: label, value });
      waiting = [];
    }
    return {
      kind: 'match',
      subject: this.evaluate(node.expression, scope),
      arms,
      otherwise: otherwise ?? rest(),
    };
  }

  private effect(node: ts.Expression, scope: Scope): void {
    if (!ts.isCallExpression(node) || !/^use[A-Z]/.test(calleeName(node))) return;
    if (calleeName(node) === 'useTranslation') return;
    const written = /(\w+)\.current\.(innerHTML|textContent|innerText)\s*=/.exec(node.getText());
    if (written) {
      const texts = this.inputs(node, scope).filter((input) => input.shape.kind === 'text');
      if (texts.length > 0) scope.set(`written:${written[1]}`, { kind: 'template', parts: texts });
      this.skip('text written straight into the page by code, shown as plain text', node);
      return;
    }
    this.skip(`${calleeName(node)} runs code when the screen changes`, node);
  }

  private bindVariable(node: ts.VariableDeclaration, scope: Scope): void {
    if (!node.initializer) return;
    let value = this.evaluate(node.initializer, scope);
    if (ts.isIdentifier(node.name)) {
      const name = node.name.text;
      if (value.kind === 'function') value = { ...value, name };
      if (isLogic(value)) value = { kind: 'named', name, value };
      if (value.kind === 'data' && value.root.kind === 'computed' && value.path.length === 0) {
        value = { ...value, root: { ...value.root, name } };
      }
    }
    this.bind(node.name, value, scope);
  }

  private identifier(node: ts.Identifier, scope: Scope): Value {
    const known = scope.get(node.text);
    if (known) return known;
    if (node.text === 'undefined') return NOTHING;

    const imported = this.project.importOf(node);
    const symbol = this.project.symbolAt(node);
    if (!symbol || !this.project.isLocal(symbol)) {
      return imported ? { kind: 'external', ...imported } : this.unknown(node, scope);
    }
    const constant = this.constants.get(symbol);
    if (constant) return constant;
    const value = this.fromSymbol(symbol) ?? this.unknown(node, scope);
    this.constants.set(symbol, value);
    return value;
  }

  private fromSymbol(symbol: ts.Symbol): Value | undefined {
    const component = this.project.componentFrom(symbol);
    if (component) return { kind: 'component', component };
    const [declaration] = symbol.declarations ?? [];
    if (!declaration) return undefined;
    if (ts.isEnumDeclaration(declaration)) {
      const entries = new Map<string, Value>();
      for (const item of declaration.members) {
        entries.set(item.name.getText(), literal(this.project.constant(item) ?? item.name.getText()));
      }
      return { kind: 'object', entries };
    }
    if (ts.isFunctionDeclaration(declaration)) {
      return { kind: 'function', name: symbol.name, node: declaration, scope: new Scope() };
    }
    if (ts.isVariableDeclaration(declaration) && declaration.initializer && !this.busy.has(declaration)) {
      const list = declaration.parent;
      if (ts.isVariableDeclarationList(list) && !(list.flags & ts.NodeFlags.Const)) return undefined;
      this.busy.add(declaration);
      const value = this.evaluate(declaration.initializer, new Scope());
      this.busy.delete(declaration);
      return value.kind === 'function' ? { ...value, name: symbol.name } : value;
    }
    return undefined;
  }

  private property(node: ts.PropertyAccessExpression, scope: Scope): Value {
    const owner = this.evaluate(node.expression, scope);
    if (['data', 'rest', 'object', 'array', 'choose', 'match', 'external', 'translator', 'named'].includes(owner.kind)) {
      if (owner.kind === 'object' && !owner.entries.has(node.name.text)) return this.unknown(node, scope);
      return member(owner, node.name.text, this.project.shapeOf(node));
    }
    return this.unknown(node, scope);
  }

  private element(node: ts.ElementAccessExpression, scope: Scope): Value {
    const owner = this.evaluate(node.expression, scope);
    const key = this.evaluate(node.argumentExpression, scope);
    const shape: Shape = this.project.shapeOf(node);
    if (key.kind === 'literal') return member(owner, String(key.value), shape);
    if (owner.kind === 'object' && key.kind === 'data') {
      const arms = [...owner.entries].map(([name, value]) => ({ literal: name, value }));
      return { kind: 'match', subject: key, arms, otherwise: NOTHING };
    }
    return this.unknown(node, scope);
  }

  private prefix(node: ts.PrefixUnaryExpression, scope: Scope): Value {
    const value = this.evaluate(node.operand, scope);
    if (node.operator === ts.SyntaxKind.ExclamationToken) return negate(value);
    if (node.operator === ts.SyntaxKind.MinusToken && value.kind === 'literal') return literal(-Number(value.value));
    return this.unknown(node, scope);
  }

  private binary(node: ts.BinaryExpression, scope: Scope): Value {
    const left = this.evaluate(node.left, scope);
    const right = this.evaluate(node.right, scope);
    switch (node.operatorToken.kind) {
      case ts.SyntaxKind.AmpersandAmpersandToken:
        if (left.kind === 'literal') return left.value ? right : left;
        return { kind: 'and', left, right };
      case ts.SyntaxKind.BarBarToken:
      case ts.SyntaxKind.QuestionQuestionToken:
        if (left.kind === 'literal') return left.value === null || left.value === false ? right : left;
        if (right.kind === 'literal' && !right.value) return left;
        return { kind: 'or', left, right };
      case ts.SyntaxKind.EqualsEqualsEqualsToken:
      case ts.SyntaxKind.EqualsEqualsToken:
        return { kind: 'compare', operator: '==', left, right };
      case ts.SyntaxKind.ExclamationEqualsEqualsToken:
      case ts.SyntaxKind.ExclamationEqualsToken:
        return { kind: 'compare', operator: '!=', left, right };
      case ts.SyntaxKind.GreaterThanToken:
      case ts.SyntaxKind.LessThanToken:
      case ts.SyntaxKind.GreaterThanEqualsToken:
      case ts.SyntaxKind.LessThanEqualsToken:
        return { kind: 'compare', operator: node.operatorToken.getText(), left, right };
      case ts.SyntaxKind.PlusToken:
        if (this.project.shapeOf(node).kind === 'text') return { kind: 'template', parts: [left, right] };
        return this.unknown(node, scope);
      default:
        return this.unknown(node, scope);
    }
  }

  private object(node: ts.ObjectLiteralExpression, scope: Scope): Value {
    const entries = new Map<string, Value>();
    for (const property of node.properties) {
      if (ts.isPropertyAssignment(property)) {
        entries.set(this.propertyName(property.name, scope), this.evaluate(property.initializer, scope));
      } else if (ts.isShorthandPropertyAssignment(property)) {
        entries.set(property.name.text, this.identifier(property.name, scope));
      } else if (ts.isSpreadAssignment(property)) {
        const spread = this.evaluate(property.expression, scope);
        if (spread.kind === 'object') for (const [key, value] of spread.entries) entries.set(key, value);
      }
    }
    return { kind: 'object', entries };
  }

  private propertyName(name: ts.PropertyName, scope: Scope): string {
    if (ts.isComputedPropertyName(name)) {
      const value = this.evaluate(name.expression, scope);
      return value.kind === 'literal' ? String(value.value) : name.getText();
    }
    return ts.isStringLiteralLike(name) || ts.isNumericLiteral(name) ? name.text : name.getText();
  }

  private array(node: ts.ArrayLiteralExpression, scope: Scope): Value {
    const items: Value[] = [];
    for (const element of node.elements) {
      if (ts.isSpreadElement(element)) {
        const spread = this.evaluate(element.expression, scope);
        if (spread.kind !== 'array') return this.unknown(node, scope);
        items.push(...spread.items);
      } else {
        items.push(this.evaluate(element, scope));
      }
    }
    return { kind: 'array', items };
  }

  private call(node: ts.CallExpression, scope: Scope): Value {
    const callee = node.expression;
    if (ts.isPropertyAccessExpression(callee) && callee.name.text === 'map' && node.arguments[0]) {
      const source = this.evaluate(callee.expression, scope);
      const callback = this.evaluate(node.arguments[0], scope);
      const list = source.kind === 'array' || source.kind === 'data' ? source : this.unknown(callee.expression, scope);
      if (callback.kind === 'function' && (containsJsx(callback.node) || source.kind === 'array')) {
        return this.list(list, callback, node);
      }
      return this.unknown(node, scope);
    }

    const target = this.evaluate(callee, scope);
    const inputs = () => this.callInputs(node, scope);
    const fromLibrary = callLibrary(this, target, inputs, node, scope);
    if (fromLibrary) return fromLibrary;

    if (target.kind === 'function' && !/^use[A-Z]/.test(target.name ?? '')) {
      if (!this.busy.has(target.node)) {
        this.busy.add(target.node);
        const result = this.apply(target, inputs());
        this.busy.delete(target.node);
        if (result && isVisual(result)) return result;
      }
    }
    return this.unknown(node, scope);
  }

  private typeOf(node: ts.TypeOfExpression, scope: Scope): Value {
    const value = this.evaluate(node.expression, scope);
    const known = typeName(value);
    if (known) return literal(known);
    const data = this.unknown(node, scope, `${node.expression.getText()} type`);
    const root = { kind: 'computed' as const, name: data.root.name, source: node.getText(), typeOf: value };
    return { ...data, root, shape: { kind: 'text' } };
  }

  private callInputs(node: ts.CallExpression, scope: Scope): Value[] {
    return node.arguments.flatMap((argument) => {
      if (!ts.isSpreadElement(argument)) return [this.evaluate(argument, scope)];
      const spread = this.evaluate(argument.expression, scope);
      return spread.kind === 'array' ? spread.items : [spread];
    });
  }
}

class PropEntries extends Map<string, Value> {
  private readonly project: Project;
  private readonly owner: ts.Node;

  constructor(project: Project, owner: ts.Node) {
    super();
    this.project = project;
    this.owner = owner;
  }

  override has(): boolean {
    return true;
  }

  override get(name: string): Value {
    return {
      kind: 'data',
      root: { kind: 'prop', name },
      path: [],
      shape: this.project.shapeOfProperty(this.owner, name),
      inputs: [],
    };
  }
}

function isLogic(value: Value): boolean {
  const kinds = ['and', 'or', 'not', 'compare', 'choose', 'match', 'template'];
  return kinds.includes(value.kind) && !isVisual(value) && !isObject(value) && leaves(value).length > 0;
}

function isObject(value: Value): boolean {
  if (value.kind === 'choose') return isObject(value.yes) || isObject(value.no);
  if (value.kind === 'match') return value.arms.some((arm) => isObject(arm.value));
  if (value.kind === 'and' || value.kind === 'or') return isObject(value.right);
  if (value.kind === 'data') return ['object', 'element', 'action', 'icon', 'list'].includes(value.shape.kind);
  return ['object', 'array', 'function'].includes(value.kind);
}

function isVisual(value: Value): boolean {
  switch (value.kind) {
    case 'jsx':
    case 'created':
    case 'sequence':
    case 'classes':
    case 'external':
    case 'component':
    case 'list':
      return true;
    case 'choose':
      return isVisual(value.yes) || isVisual(value.no);
    case 'match':
      return value.arms.some((arm) => isVisual(arm.value)) || isVisual(value.otherwise);
    case 'and':
    case 'or':
      return isVisual(value.right);
    default:
      return false;
  }
}

export function calleeName(node: ts.CallExpression): string {
  const callee = node.expression;
  if (ts.isPropertyAccessExpression(callee)) return callee.name.text;
  return ts.isIdentifier(callee) ? callee.text : '';
}

function nameFor(node: ts.Node): string {
  const callee = ts.isCallExpression(node) ? calleeName(node) : '';
  if (/^(is|has|can|should)[A-Z]/.test(callee)) return callee;
  for (let parent = node.parent; parent; parent = parent.parent) {
    if (ts.isJsxAttribute(parent) || ts.isPropertyAssignment(parent)) return parent.name.getText();
    if (ts.isVariableDeclaration(parent) && ts.isIdentifier(parent.name)) return parent.name.text;
    if (!ts.isParenthesizedExpression(parent) && !ts.isJsxExpression(parent)) break;
  }
  if (ts.isCallExpression(node)) {
    const name = calleeName(node).replace(/^(get|format|to|use)(?=[A-Z])/, '');
    return name || 'value';
  }
  if (ts.isPropertyAccessExpression(node)) return node.name.text;
  if (ts.isIdentifier(node)) return node.text;
  return 'value';
}

function visibleText(text: string): string {
  if (!/\n/.test(text)) return decodeEntities(text);
  const lines = text.split(/\r?\n/);
  const kept = lines
    .map((line, index) => {
      let result = line.replaceAll('\t', ' ');
      if (index > 0) result = result.trimStart();
      if (index < lines.length - 1) result = result.trimEnd();
      return result;
    })
    .filter((line) => line !== '');
  return decodeEntities(kept.join(' '));
}

const ENTITIES: Record<string, string> = {
  nbsp: '\u00a0',
  amp: '&',
  lt: '<',
  gt: '>',
  quot: '"',
  apos: "'",
  middot: '·',
  bull: '•',
  hellip: '…',
  mdash: '—',
  ndash: '–',
  copy: '©',
  rarr: '→',
  larr: '←',
  times: '×',
};

function decodeEntities(text: string): string {
  return text.replace(/&(#x?[\da-f]+|\w+);/gi, (whole, name: string) => {
    if (name.startsWith('#x')) return String.fromCodePoint(Number.parseInt(name.slice(2), 16));
    if (name.startsWith('#')) return String.fromCodePoint(Number(name.slice(1)));
    return ENTITIES[name] ?? whole;
  });
}
