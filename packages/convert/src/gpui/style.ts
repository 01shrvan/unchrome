import { type Color, parseColor } from '../css/color.ts';
import type { Style } from '../css/cascade.ts';
import { type Length, parseLength } from '../css/length.ts';
import { splitTopLevel } from '../css/text.ts';
import { decimal, quoted } from '../rust/names.ts';
import { pixels, type ThemeTokens } from './theme.ts';

export interface StyleContext {
  tokens: ThemeTokens;
  styles: Map<string, Style>;
  textColor: Map<string, { value: string; token: string | undefined }>;
  fontSize: number;
  asChange: boolean;
  isPicture?: boolean;
  dropped: (property: string, value: string) => void;
}

const STEPS: Record<number, string> = {
  0: '0',
  2: '0p5',
  4: '1',
  6: '1p5',
  8: '2',
  10: '2p5',
  12: '3',
  14: '3p5',
};
for (const step of [4, 5, 6, 7, 8, 9, 10, 11, 12, 16, 20, 24, 32, 40, 48, 56, 64, 72, 80, 96]) {
  STEPS[step * 4] = String(step);
}

const KEYWORD_CALLS: Record<string, Record<string, string>> = {
  display: { block: 'block', flex: 'flex', grid: 'grid', none: 'hidden', 'inline-flex': 'flex', 'inline-grid': 'grid' },
  'flex-direction': { row: 'flex_row', column: 'flex_col', 'row-reverse': 'flex_row_reverse', 'column-reverse': 'flex_col_reverse' },
  'flex-wrap': { wrap: 'flex_wrap', 'wrap-reverse': 'flex_wrap_reverse', nowrap: 'flex_nowrap' },
  'align-items': { center: 'items_center', start: 'items_start', 'flex-start': 'items_start', end: 'items_end', 'flex-end': 'items_end', baseline: 'items_baseline', stretch: 'items_stretch' },
  'align-self': { center: 'self_center', start: 'self_start', 'flex-start': 'self_flex_start', end: 'self_end', 'flex-end': 'self_flex_end', baseline: 'self_baseline', stretch: 'self_stretch' },
  'justify-content': { center: 'justify_center', start: 'justify_start', 'flex-start': 'justify_start', end: 'justify_end', 'flex-end': 'justify_end', 'space-between': 'justify_between', 'space-around': 'justify_around', 'space-evenly': 'justify_evenly' },
  'align-content': { center: 'content_center', start: 'content_start', 'flex-start': 'content_start', end: 'content_end', 'flex-end': 'content_end', 'space-between': 'content_between', 'space-around': 'content_around', stretch: 'content_stretch' },
  position: { relative: 'relative', absolute: 'absolute', fixed: 'absolute', static: '' },
  visibility: { hidden: 'invisible', collapse: 'invisible', visible: 'visible' },
  'text-align': { center: 'text_center', right: 'text_right', end: 'text_right', left: 'text_left', start: 'text_left' },
  'font-style': { italic: 'italic', normal: 'not_italic' },
  'white-space': { nowrap: 'whitespace_nowrap', normal: 'whitespace_normal' },
  'text-decoration-line': { underline: 'underline', 'line-through': 'line_through', none: 'text_decoration_none' },
};

const UNCHANGED: Record<string, string> = {
  display: 'block',
  'flex-direction': 'row',
  'flex-wrap': 'nowrap',
  'align-content': 'flex-start',
  'justify-content': 'flex-start',
  visibility: 'visible',
  'font-style': 'normal',
  'white-space': 'normal',
  'text-decoration-line': 'none',
};

const CURSORS: Record<string, string> = {
  pointer: 'cursor_pointer',
  text: 'cursor_text',
  move: 'cursor_move',
  'not-allowed': 'cursor_not_allowed',
  grab: 'cursor_grab',
  grabbing: 'cursor_grabbing',
  crosshair: 'cursor_crosshair',
  default: 'cursor_default',
  'col-resize': 'cursor_col_resize',
  'row-resize': 'cursor_row_resize',
  'ew-resize': 'cursor_ew_resize',
  'ns-resize': 'cursor_ns_resize',
};

const WEIGHTS: Record<number, string> = {
  100: 'THIN',
  200: 'EXTRA_LIGHT',
  300: 'LIGHT',
  400: 'NORMAL',
  500: 'MEDIUM',
  600: 'SEMIBOLD',
  700: 'BOLD',
  800: 'EXTRA_BOLD',
  900: 'BLACK',
};

const WITHOUT_EFFECT = new Set(
  `box-sizing appearance -webkit-appearance -moz-appearance resize tab-size vertical-align list-style
  list-style-type font-feature-settings font-variation-settings -webkit-font-smoothing
  -webkit-text-size-adjust -webkit-tap-highlight-color text-rendering text-indent text-underline-offset
  outline outline-offset outline-width outline-style outline-color justify-items
  border-collapse transition transition-property transition-duration transition-timing-function
  transition-delay transition-behavior will-change content-visibility isolation user-select
  -webkit-user-select pointer-events scrollbar-width scrollbar-gutter scrollbar-color color-scheme
  -webkit-app-region app-region overscroll-behavior contain hyphens overflow-wrap word-break float
  object-position touch-action fill stroke speak quotes field-sizing grid-area
  grid-template-areas content background-position background-repeat background-clip background-size
  text-wrap scroll-behavior overflow-anchor`.split(/\s+/),
);

const MOTION = /^(animation|transition)/;

export function printStyle(context: StyleContext): string[] {
  return new StylePrinter(context).print();
}

class StylePrinter {
  private readonly context: StyleContext;
  private readonly style: Style;
  private readonly left: Set<string>;
  private readonly calls: string[] = [];

  constructor(context: StyleContext) {
    this.context = context;
    this.style = [...context.styles.values()][0] ?? new Map();
    this.left = new Set(this.style.keys());
  }

  print(): string[] {
    this.keyword('position');
    this.insets();
    this.keyword('display');
    this.keyword('flex-direction');
    this.keyword('flex-wrap');
    this.keyword('align-items');
    this.keyword('align-content');
    this.keyword('justify-content');
    this.keyword('align-self');
    this.gaps();
    this.flexItem();
    this.grid();
    this.sizes();
    this.box('padding', 'p');
    this.box('margin', 'm');
    this.borders();
    this.corners();
    this.backgrounds();
    this.text();
    this.overflow();
    this.effects();
    this.reportLeft();
    return this.calls;
  }

  private take(property: string): string | undefined {
    this.left.delete(property);
    return this.style.get(property)?.value;
  }

  private add(name: string, argument = ''): void {
    if (name) this.calls.push(`.${name}(${argument})`);
  }

  private drop(property: string, value: string): void {
    this.context.dropped(property, value);
  }

  private keyword(property: string): void {
    const value = this.take(property);
    if (value === undefined || ['normal', 'auto', 'legacy'].includes(value)) return;
    if (!this.context.asChange && UNCHANGED[property] === value) return;
    if (property === 'display' && ['inline', 'inline-block', 'contents', 'list-item'].includes(value)) return;
    const call = KEYWORD_CALLS[property]?.[value];
    if (call === undefined) this.drop(property, value);
    else this.add(call);
  }

  private length(property: string): Length | undefined {
    const value = this.take(property);
    if (value === undefined) return undefined;
    const length = parseLength(value, this.context.fontSize);
    if (!length && !['none', 'normal', 'max-content', 'min-content', 'fit-content'].includes(value)) {
      this.drop(property, value);
    }
    return length;
  }

  private sized(name: string, length: Length | undefined, zero = false): void {
    if (!length) return;
    if (length.unit === 'auto') {
      this.add(`${name}_auto`);
      return;
    }
    const isZero = length.value === 0;
    if (isZero && !zero && !this.context.asChange) return;
    if (length.unit === 'px' || (length.unit === 'number' && isZero)) {
      const step = length.value >= 0 ? STEPS[length.value] : undefined;
      if (length.value === 1) this.add(`${name}_px`);
      else if (step !== undefined) this.add(`${name}_${step}`);
      else this.add(name, pixels(length.value));
    } else if (length.unit === 'percent') {
      if (length.value === 100) this.add(`${name}_full`);
      else this.add(name, `relative(${decimal(length.value / 100)})`);
    } else if (length.unit === 'viewport-height') {
      this.add(name, viewport('height', length.value));
    } else if (length.unit === 'viewport-width') {
      this.add(name, viewport('width', length.value));
    }
  }

  private insets(): void {
    const values = ['top', 'right', 'bottom', 'left'].map(
      (side) => [side, this.length(side)] as const,
    );
    const set = values.filter(([, length]) => length && length.unit !== 'auto');
    if (set.length === 4 && set.every(([, length]) => same(length, set[0]?.[1]))) {
      this.sized('inset', set[0]?.[1], true);
      return;
    }
    for (const [side, length] of set) this.sized(side, length, true);
  }

  private gaps(): void {
    const row = this.length('row-gap');
    const column = this.length('column-gap');
    if (same(row, column)) this.sized('gap', row);
    else {
      this.sized('gap_y', row);
      this.sized('gap_x', column);
    }
  }

  private flexItem(): void {
    const grow = this.take('flex-grow');
    const shrink = this.take('flex-shrink');
    const basis = this.take('flex-basis');
    if (grow === '1' && shrink === '1' && basis === '0%') return this.add('flex_1');
    if (grow === '1' && shrink === '1' && basis === 'auto') return this.add('flex_auto');
    if (grow === '0' && shrink === '0') return this.add('flex_none');
    if (grow && (grow !== '0' || this.context.asChange)) {
      if (grow === '0' || grow === '1') this.add(`flex_grow_${grow}`);
      else this.add('flex_grow', decimal(Number(grow)));
    }
    if (shrink && (shrink !== '1' || this.context.asChange)) {
      if (shrink === '0' || shrink === '1') this.add(`flex_shrink_${shrink}`);
      else this.add('flex_shrink', decimal(Number(shrink)));
    }
    const length = basis && basis !== 'auto' ? parseLength(basis, this.context.fontSize) : undefined;
    if (length?.unit === 'px') this.add('flex_basis', pixels(length.value));
    if (length?.unit === 'percent') this.add('flex_basis', `relative(${decimal(length.value / 100)})`);
  }

  private grid(): void {
    for (const [property, name] of [
      ['grid-template-columns', 'grid_cols'],
      ['grid-template-rows', 'grid_rows'],
    ] as const) {
      const value = this.take(property);
      if (!value || value === 'none') continue;
      const repeat = /^repeat\(\s*(\d+)\s*,\s*(minmax\(0(px)?,\s*1fr\)|1fr)\s*\)$/.exec(value);
      const count = repeat ? Number(repeat[1]) : splitTopLevel(value, ' ').filter((part) => part === '1fr').length;
      if (count > 0 && (repeat || count === splitTopLevel(value, ' ').length)) this.add(name, String(count));
      else this.drop(property, value);
    }
    for (const [property, name] of [
      ['grid-column', 'col'],
      ['grid-row', 'row'],
    ] as const) {
      const value = this.take(property);
      const span = /span\s+(\d+)/.exec(value ?? '');
      if (span) this.add(`${name}_span`, span[1]);
      else if (value === '1/-1' || value === '1 / -1') this.add(`${name}_span_full`);
      else if (value && value !== 'auto') this.drop(property, value);
      const start = this.take(`${property}-start`);
      if (start && /^-?\d+$/.test(start)) this.add(`${name}_start`, start);
      const end = this.take(`${property}-end`);
      if (end && /^-?\d+$/.test(end)) this.add(`${name}_end`, end);
    }
  }

  private sizes(): void {
    const width = this.length('width');
    const height = this.length('height');
    if (width && same(width, height) && width.unit !== 'auto') this.sized('size', width, true);
    else {
      if (width?.unit !== 'auto' || this.context.asChange) this.sized('w', width, true);
      if (height?.unit !== 'auto' || this.context.asChange) this.sized('h', height, true);
    }
    for (const [property, name] of [
      ['min-width', 'min_w'],
      ['min-height', 'min_h'],
      ['max-width', 'max_w'],
      ['max-height', 'max_h'],
    ] as const) {
      const length = this.length(property);
      if (length?.unit !== 'auto') this.sized(name, length, true);
    }
    const ratio = this.take('aspect-ratio');
    if (ratio && ratio !== 'auto') {
      const [width1 = 1, height1 = 1] = ratio.split('/').map(Number);
      if (width1 && height1) this.add('aspect_ratio', decimal(width1 / height1));
    }
  }

  private box(property: string, letter: string): void {
    const [top, right, bottom, left] = ['top', 'right', 'bottom', 'left'].map((side) =>
      this.length(`${property}-${side}`),
    );
    if (top && same(top, right) && same(top, bottom) && same(top, left)) {
      this.sized(letter, top);
      return;
    }
    if (same(left, right)) this.sized(`${letter}x`, left);
    else {
      this.sized(`${letter}l`, left);
      this.sized(`${letter}r`, right);
    }
    if (same(top, bottom)) this.sized(`${letter}y`, top);
    else {
      this.sized(`${letter}t`, top);
      this.sized(`${letter}b`, bottom);
    }
  }

  private borders(): void {
    const sides = ['top', 'right', 'bottom', 'left'] as const;
    const widths = sides.map((side) => {
      const length = this.length(`border-${side}-width`);
      const lineStyle = this.take(`border-${side}-style`);
      if (!length || length.unit === 'auto') return undefined;
      return lineStyle === 'none' || lineStyle === 'hidden' ? 0 : length.value;
    });
    const colors = sides.map((side) => `border-${side}-color`);
    for (const color of colors) this.left.delete(color);

    const visible = sides.filter((_, index) => (widths[index] ?? 0) > 0);
    const [first] = widths;
    if (first !== undefined && widths.every((width) => width === first)) this.borderWidth('border', first);
    else {
      sides.forEach((side, index) => this.borderWidth(`border_${side[0]}`, widths[index]));
    }
    if (this.style.get('border-top-style')?.value === 'dashed' && visible.length > 0) this.add('border_dashed');

    const shown = visible[0] ? `border-${visible[0]}-color` : colors.find((color) => this.style.has(color));
    if (!shown || (visible.length === 0 && !this.context.asChange)) return;
    const color = this.color(shown);
    if (color) this.add('border_color', color);
    const different = visible.some(
      (side) => this.style.get(`border-${side}-color`)?.value !== this.style.get(shown)?.value,
    );
    if (different) this.drop('border-color', 'a different colour on each side');
  }

  private borderWidth(name: string, width: number | undefined): void {
    if (width === undefined || (width === 0 && !this.context.asChange)) return;
    if (Number.isInteger(width) && width <= 8) this.add(`${name}_${width}`);
    else this.add(name, pixels(width));
  }

  private corners(): void {
    const names = ['top-left', 'top-right', 'bottom-right', 'bottom-left'];
    const values = names.map((name) => this.length(`border-${name}-radius`));
    const letters = ['tl', 'tr', 'br', 'bl'];
    if (values[0] && values.every((value) => same(value, values[0]))) {
      this.radius('rounded', values[0]);
      return;
    }
    values.forEach((value, index) => this.radius(`rounded_${letters[index]}`, value));
  }

  private radius(name: string, length: Length | undefined): void {
    if (!length || length.unit === 'auto') return;
    if (length.value === 0 && !this.context.asChange) return;
    if (length.unit === 'percent' || length.value >= 999) this.add(`${name}_full`);
    else this.add(name, pixels(length.value));
  }

  private backgrounds(): void {
    const image = this.take('background-image');
    if (image && image !== 'none') this.drop('background-image', image);
    const value = this.style.get('background-color')?.value;
    this.left.delete('background-color');
    if (!value) return;
    if (!this.context.asChange && parseColor(value)?.alpha === 0) return;
    const color = this.color('background-color');
    if (color) this.add('bg', color);
  }

  private text(): void {
    const family = this.take('font-family');
    if (family && /mono|consolas|courier/i.test(family)) this.add('font_family', quoted('Consolas'));
    else if (family && !/^(inherit|-apple-system|system-ui|ui-sans-serif|sans-serif|BlinkMacSystemFont)/.test(family)) {
      const [first = ''] = splitTopLevel(family, ',');
      this.add('font_family', quoted(first.replaceAll(/["']/g, '')));
    }

    const size = this.take('font-size');
    const length = size ? parseLength(size, this.context.fontSize) : undefined;
    if (length?.unit === 'px') this.add('text_size', pixels(length.value));
    if (length?.unit === 'percent') this.add('text_size', pixels((length.value / 100) * this.context.fontSize));

    const lineHeight = this.take('line-height');
    const line = lineHeight ? parseLength(lineHeight, this.context.fontSize) : undefined;
    if (line?.unit === 'number') this.add('line_height', `relative(${decimal(line.value)})`);
    if (line?.unit === 'percent') this.add('line_height', `relative(${decimal(line.value / 100)})`);
    if (line?.unit === 'px') this.add('line_height', pixels(line.value));

    const weight = this.take('font-weight');
    const number = weight === 'bold' || weight === 'bolder' ? 700 : weight === 'normal' ? 400 : Number(weight);
    const name = WEIGHTS[Math.round(number / 100) * 100];
    if (name) this.add('font_weight', `FontWeight::${name}`);

    this.keyword('font-style');
    this.keyword('text-align');
    this.keyword('text-decoration-line');
    this.left.delete('color');
    if (this.style.has('color')) {
      const color = this.color('color');
      if (color) this.add('text_color', color);
    }
    const transform = this.take('text-transform');
    if (transform && transform !== 'none') this.drop('text-transform', transform);
  }

  private overflow(): void {
    const x = this.take('overflow-x');
    const y = this.take('overflow-y');
    if (this.context.isPicture) return;
    const ellipsis = this.take('text-overflow') === 'ellipsis';
    const clamp = this.take('-webkit-line-clamp') ?? this.take('line-clamp');
    this.left.delete('-webkit-box-orient');
    if (clamp && /^\d+$/.test(clamp)) this.add('line_clamp', clamp);
    if (ellipsis && x === 'hidden' && this.style.get('white-space')?.value === 'nowrap') {
      this.left.delete('white-space');
      this.add('truncate');
      return;
    }
    this.keyword('white-space');
    if (ellipsis) this.add('text_ellipsis');
    const hides = (value: string | undefined) => value === 'hidden' || value === 'clip';
    const scrolls = (value: string | undefined) => value === 'auto' || value === 'scroll';
    if (hides(x) && hides(y)) this.add('overflow_hidden');
    else {
      if (hides(x)) this.add('overflow_x_hidden');
      if (hides(y)) this.add('overflow_y_hidden');
    }
    if (scrolls(x)) this.add('overflow_x_scroll');
    if (scrolls(y)) this.add('overflow_y_scroll');
  }

  private effects(): void {
    const opacity = this.take('opacity');
    if (opacity) {
      const length = parseLength(opacity);
      const value = length && length.unit !== 'auto' ? (length.unit === 'percent' ? length.value / 100 : length.value) : 1;
      if (value !== 1 || this.context.asChange) this.add('opacity', decimal(value));
    }
    this.keyword('visibility');
    const cursor = this.take('cursor');
    if (cursor && cursor !== 'auto' && cursor !== 'inherit') {
      const call = CURSORS[cursor];
      if (call && (call !== 'cursor_default' || this.context.asChange)) this.add(call);
      if (!call) this.drop('cursor', cursor);
    }
    const shadow = this.take('box-shadow');
    if (shadow) this.shadow(shadow);
    for (const property of ['transform', 'translate', 'rotate', 'scale', 'filter', 'backdrop-filter', 'clip-path', 'mask', 'mask-image', 'mix-blend-mode']) {
      const value = this.take(property);
      if (value && value !== 'none') this.drop(property, value);
    }
    this.left.delete('-webkit-backdrop-filter');
    const layer = this.take('z-index');
    if (layer && layer !== 'auto' && layer !== '0') this.drop('z-index', layer);
  }

  private shadow(value: string): void {
    const layers = splitTopLevel(value, ',').map((text) => this.shadowLayer(text));
    const visible = layers.filter((layer) => layer !== undefined);
    if (visible.length > 0) this.add('shadow', `vec![${visible.join(', ')}]`);
    else if (this.context.asChange) this.add('shadow_none');
  }

  private shadowLayer(text: string): string | undefined {
    const parts = splitTopLevel(text, ' ');
    const lengths = parts.map((part) => parseLength(part)).filter((length) => length !== undefined);
    const colorText = parts.find((part) => parseColor(part));
    const color = colorText ? parseColor(colorText) : undefined;
    if (!color || color.alpha === 0 || lengths.length < 2) return undefined;
    const [x = 0, y = 0, blur = 0, spread = 0] = lengths.map((length) =>
      length.unit === 'auto' ? 0 : length.value,
    );
    if (x === 0 && y === 0 && blur === 0 && spread === 0) return undefined;
    const name = this.style.get('box-shadow')?.token ?? 'shadow';
    const field = this.context.tokens.use(name, this.sameEverywhere(color));
    return `BoxShadow { color: theme.${field}, offset: point(${pixels(x)}, ${pixels(y)}), blur_radius: ${pixels(blur)}, spread_radius: ${pixels(spread)}, inset: ${parts.includes('inset')} }`;
  }

  private sameEverywhere(color: Color): Map<string, Color> {
    return new Map([...this.context.styles.keys()].map((mode) => [mode, color]));
  }

  private color(property: string): string | undefined {
    const colors = new Map<string, Color>();
    let name: string | undefined;
    for (const [mode, style] of this.context.styles) {
      let entry = style.get(property);
      if (entry?.value === 'currentcolor' || entry?.value === 'currentColor') {
        entry = property === 'color' ? undefined : (style.get('color') ?? this.context.textColor.get(mode));
      }
      const color = entry ? parseColor(entry.value) : undefined;
      if (!color) continue;
      colors.set(mode, color);
      name ??= entry?.token;
    }
    if (colors.size === 0) {
      const value = this.style.get(property)?.value;
      if (value && !/^currentcolor$/i.test(value)) this.drop(property, value);
      return undefined;
    }
    for (const mode of this.context.styles.keys()) {
      if (!colors.has(mode)) colors.set(mode, [...colors.values()][0] as Color);
    }
    return `theme.${this.context.tokens.use(name ?? property, colors)}`;
  }

  private reportLeft(): void {
    for (const property of this.left) {
      const value = this.style.get(property)?.value ?? '';
      if (MOTION.test(property) && value !== 'none' && property.startsWith('animation')) this.drop(property, value);
      else if (!WITHOUT_EFFECT.has(property) && !MOTION.test(property)) this.drop(property, value);
    }
  }
}

function same(left: Length | undefined, right: Length | undefined): boolean {
  if (!left || !right) return left === right;
  if (left.unit === 'auto' || right.unit === 'auto') return left.unit === right.unit;
  return left.value === right.value && (left.unit === right.unit || left.value === 0);
}

function viewport(side: 'width' | 'height', percent: number): string {
  const size = `window.viewport_size().${side}`;
  return percent === 100 ? size : `${size} * ${decimal(percent / 100)}`;
}
