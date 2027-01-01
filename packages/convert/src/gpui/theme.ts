import { type Color, hexDigits } from '../css/color.ts';
import { decimal, snakeCase } from '../rust/names.ts';

interface Token {
  field: string;
  colors: Map<string, Color>;
}

export class ThemeTokens {
  readonly modes: string[];
  private readonly tokens: Token[] = [];

  constructor(modes: string[]) {
    this.modes = modes;
  }

  get size(): number {
    return this.tokens.length;
  }

  use(name: string, colors: Map<string, Color>): string {
    const signature = [...colors.values()].map(hexDigits).join();
    const same = (token: Token) => [...token.colors.values()].map(hexDigits).join() === signature;
    const wanted = snakeCase(name.replace(/^--(tw-|color-)?/, ''));
    const existing = this.tokens.find((token) => token.field.startsWith(wanted) && same(token));
    if (existing) return existing.field;

    let field = wanted;
    for (let number = 2; this.tokens.some((token) => token.field === field); number += 1) {
      field = `${wanted}_${number}`;
    }
    this.tokens.push({ field, colors });
    return field;
  }

  print(): string {
    const sorted = [...this.tokens].sort((left, right) => left.field.localeCompare(right.field));
    const fields = sorted.map((token) => `    pub ${token.field}: Hsla,`).join('\n');
    const builders = this.modes.map((mode) => {
      const values = sorted.map(
        (token) => `            ${token.field}: ${printColor(token.colors.get(mode))},`,
      );
      return `    pub fn ${snakeCase(mode)}() -> Self {\n        Self {\n${values.join('\n')}\n        }\n    }`;
    });
    const first = snakeCase(this.modes[0] ?? 'light');
    return `use gpui::{App, Global, Hsla, rgba};

#[derive(Clone, Copy)]
pub struct Theme {
${fields}
}

impl Global for Theme {}

impl Theme {
${builders.join('\n\n')}

    pub fn of(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_else(Self::${first})
    }
}
`;
  }
}

function printColor(color: Color | undefined): string {
  return color ? `rgba(0x${hexDigits(color)}).into()` : 'gpui::transparent_black()';
}

export function pixels(value: number): string {
  return `px(${decimal(value)})`;
}
