import path from 'node:path';
import ts from 'typescript';

import type { ComponentSource, Shape } from './values.ts';

const ELEMENT_TYPES = /\b(ReactNode|ReactElement|JSX\.Element|ReactChild|PropsWithChildren)\b/;
const ICON_TYPES = /\b(\w*Icon\w*|FC|ComponentType|ElementType|FunctionComponent)\b/;

export class Project {
  readonly folder: string;
  private readonly program: ts.Program;
  private readonly checker: ts.TypeChecker;

  constructor(entries: string[]) {
    const [first = '.'] = entries;
    const config = ts.findConfigFile(path.dirname(first), ts.sys.fileExists);
    this.folder = config ? path.dirname(config) : path.dirname(first);
    const settings = config
      ? ts.parseJsonConfigFileContent(
          ts.readConfigFile(config, ts.sys.readFile).config,
          ts.sys,
          this.folder,
        ).options
      : {};
    this.program = ts.createProgram(entries, {
      ...settings,
      jsx: ts.JsxEmit.Preserve,
      allowJs: true,
      noEmit: true,
      incremental: false,
      composite: false,
      tsBuildInfoFile: undefined,
      skipLibCheck: true,
      types: [],
    });
    this.checker = this.program.getTypeChecker();
  }

  file(name: string): ts.SourceFile {
    const file = this.program.getSourceFile(name);
    if (!file) throw new Error(`Could not read ${name}`);
    return file;
  }

  relative(file: ts.SourceFile): string {
    return path.relative(this.folder, file.fileName).replaceAll('\\', '/');
  }

  components(file: ts.SourceFile): ComponentSource[] {
    const symbol = this.checker.getSymbolAtLocation(file);
    const exported = symbol ? this.checker.getExportsOfModule(symbol) : [];
    return exported
      .map((item) => this.componentFrom(this.follow(item)))
      .filter((component) => component !== undefined);
  }

  symbolAt(node: ts.Node): ts.Symbol | undefined {
    const symbol = this.checker.getSymbolAtLocation(node);
    return symbol && this.follow(symbol);
  }

  importOf(node: ts.Node): { module: string; name: string } | undefined {
    const symbol = this.checker.getSymbolAtLocation(node);
    for (const declaration of symbol?.declarations ?? []) {
      const statement = ts.findAncestor(declaration, ts.isImportDeclaration);
      if (!statement || !ts.isStringLiteral(statement.moduleSpecifier)) continue;
      const module = statement.moduleSpecifier.text;
      if (ts.isImportSpecifier(declaration)) {
        return { module, name: (declaration.propertyName ?? declaration.name).text };
      }
      return { module, name: ts.isNamespaceImport(declaration) ? '*' : 'default' };
    }
    return undefined;
  }

  isLocal(symbol: ts.Symbol): boolean {
    const [declaration] = symbol.declarations ?? [];
    return (
      declaration !== undefined &&
      !declaration.getSourceFile().fileName.includes('/node_modules/') &&
      !declaration.getSourceFile().isDeclarationFile
    );
  }

  componentFrom(symbol: ts.Symbol): ComponentSource | undefined {
    if (!/^[A-Z]/.test(symbol.name) && symbol.name !== 'default') return undefined;
    for (const declaration of symbol.declarations ?? []) {
      const found = functionOf(declaration);
      if (found && containsJsx(found)) {
        const name = symbol.name === 'default' ? nameOf(found) : symbol.name;
        return { name, declaration: found, file: declaration.getSourceFile() };
      }
    }
    return undefined;
  }

  constant(node: ts.EnumMember): string | number | undefined {
    return this.checker.getConstantValue(node);
  }

  shapeOf(node: ts.Node): Shape {
    const name = ts.isPropertyAccessExpression(node) ? node.name : node;
    const symbol = this.checker.getSymbolAtLocation(name);
    return shape(this.checker.getTypeAtLocation(node), annotation(symbol));
  }

  shapeOfProperty(owner: ts.Node, name: string): Shape {
    const property = this.checker.getTypeAtLocation(owner).getProperty(name);
    if (!property) return { kind: name === 'children' ? 'element' : 'unknown' };
    const found = shape(this.checker.getTypeOfSymbolAtLocation(property, owner), annotation(property));
    if (property.flags & ts.SymbolFlags.Optional) found.optional = true;
    return name === 'children' ? { ...found, kind: 'element' } : found;
  }

  private follow(symbol: ts.Symbol): ts.Symbol {
    return symbol.flags & ts.SymbolFlags.Alias ? this.checker.getAliasedSymbol(symbol) : symbol;
  }
}

function functionOf(declaration: ts.Node): ComponentSource['declaration'] | undefined {
  if (ts.isFunctionDeclaration(declaration)) return declaration;
  if (ts.isExportAssignment(declaration)) return unwrapFunction(declaration.expression);
  if (ts.isVariableDeclaration(declaration) && declaration.initializer) {
    return unwrapFunction(declaration.initializer);
  }
  return undefined;
}

function unwrapFunction(node: ts.Expression): ComponentSource['declaration'] | undefined {
  if (ts.isArrowFunction(node) || ts.isFunctionExpression(node)) return node;
  if (ts.isParenthesizedExpression(node) || ts.isAsExpression(node)) return unwrapFunction(node.expression);
  if (ts.isCallExpression(node) && /(forwardRef|memo|observer)$/.test(node.expression.getText())) {
    return node.arguments[0] && unwrapFunction(node.arguments[0]);
  }
  return undefined;
}

function nameOf(node: ComponentSource['declaration']): string {
  return node.name?.text ?? path.basename(node.getSourceFile().fileName).replace(/\.[jt]sx?$/, '');
}

export function containsJsx(node: ts.Node): boolean {
  let found = false;
  const visit = (child: ts.Node) => {
    if (found) return;
    if (ts.isJsxElement(child) || ts.isJsxSelfClosingElement(child) || ts.isJsxFragment(child)) found = true;
    else ts.forEachChild(child, visit);
  };
  visit(node);
  return found;
}

function annotation(symbol: ts.Symbol | undefined): string {
  const [declaration] = symbol?.declarations ?? [];
  if (!declaration || !('type' in declaration)) return '';
  const type = declaration.type as ts.TypeNode | undefined;
  return type && typeof type.getText === 'function' ? type.getText() : '';
}

function shape(type: ts.Type, written: string): Shape {
  const parts = type.isUnion() ? type.types : [type];
  const empty = ts.TypeFlags.Undefined | ts.TypeFlags.Null | ts.TypeFlags.Void;
  const optional = parts.some((part) => part.flags & empty) || undefined;
  const present = parts.filter((part) => !(part.flags & empty));
  const all = (flag: ts.TypeFlags) =>
    present.length > 0 && present.every((part) => part.flags & flag);

  if (ELEMENT_TYPES.test(written)) {
    if (/\[\]|Array</.test(written)) return { kind: 'list', of: 'element', optional };
    return { kind: 'element', optional };
  }
  if (all(ts.TypeFlags.BooleanLike)) return { kind: 'flag', optional };
  if (all(ts.TypeFlags.NumberLike)) return { kind: 'number', optional };
  if (all(ts.TypeFlags.StringLike)) {
    const literals = present.every((part) => part.isStringLiteral())
      ? present.map((part) => (part as ts.StringLiteralType).value)
      : undefined;
    return { kind: 'text', literals, optional };
  }
  if (all(ts.TypeFlags.StringLike | ts.TypeFlags.NumberLike)) return { kind: 'text', optional };
  if (present.some((part) => part.getCallSignatures().length > 0)) return { kind: 'action', optional };
  if (ICON_TYPES.test(written)) return { kind: 'icon', optional };
  if (present.some((part) => part.flags & ts.TypeFlags.Any)) return { kind: 'unknown', optional };
  if (present.some((part) => /^(Readonly)?Array$/.test(part.symbol?.name ?? ''))) return { kind: 'list', optional };
  return { kind: present.length > 0 ? 'object' : 'unknown', optional };
}
