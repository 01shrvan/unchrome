import { parseColor } from './color.ts';
import { splitTopLevel } from './text.ts';

type Pairs = [string, string][];

const SIDES = ['top', 'right', 'bottom', 'left'] as const;
const CORNERS = ['top-left', 'top-right', 'bottom-right', 'bottom-left'] as const;
const BORDER_STYLES = new Set(['none', 'solid', 'dashed', 'dotted', 'double', 'hidden', 'inset']);

const AXES: Record<string, string[]> = {
  inline: ['left', 'right'],
  block: ['top', 'bottom'],
  'inline-start': ['left'],
  'inline-end': ['right'],
  'block-start': ['top'],
  'block-end': ['bottom'],
};

export function expand(property: string, value: string): Pairs {
  if (property === 'padding' || property === 'margin') {
    return fourSides(value).map((side, index) => [`${property}-${SIDES[index]}`, side]);
  }
  if (property === 'inset') {
    return fourSides(value).map((side, index) => [SIDES[index] as string, side]);
  }

  const logical =
    /^(padding|margin|inset)-(inline-start|inline-end|block-start|block-end|inline|block)$/.exec(
      property,
    );
  if (logical) {
    const parts = splitTopLevel(value, ' ');
    return (AXES[logical[2] as string] ?? []).map((side, index) => [
      logical[1] === 'inset' ? side : `${logical[1]}-${side}`,
      parts[index] ?? parts[0] ?? value,
    ]);
  }

  const border =
    /^border(?:-(top|right|bottom|left|inline-start|inline-end|block-start|block-end|inline|block))?(?:-(width|style|color))?$/.exec(
      property,
    );
  if (border) return expandBorder(border[1], border[2], value);

  switch (property) {
    case 'border-radius': {
      const [main = value] = splitTopLevel(value, '/');
      return fourSides(main).map((corner, index) => [`border-${CORNERS[index]}-radius`, corner]);
    }
    case 'gap':
    case 'grid-gap': {
      const [row = value, column = row] = splitTopLevel(value, ' ');
      return [
        ['row-gap', row],
        ['column-gap', column],
      ];
    }
    case 'overflow': {
      const [x = value, y = x] = splitTopLevel(value, ' ');
      return [
        ['overflow-x', x],
        ['overflow-y', y],
      ];
    }
    case 'flex':
      return expandFlex(value);
    case 'font':
      return expandFont(value);
    case 'flex-flow': {
      const parts = splitTopLevel(value, ' ');
      const wrap = parts.find((part) => part.includes('wrap')) ?? 'nowrap';
      const direction = parts.find((part) => !part.includes('wrap')) ?? 'row';
      return [
        ['flex-direction', direction],
        ['flex-wrap', wrap],
      ];
    }
    case 'place-content':
      return pair(value, 'align-content', 'justify-content');
    case 'place-items':
      return pair(value, 'align-items', 'justify-items');
    case 'place-self':
      return pair(value, 'align-self', 'justify-self');
    case 'background':
      return expandBackground(value);
    case 'text-decoration':
    case '-webkit-text-decoration': {
      const line = splitTopLevel(value, ' ').find((part) =>
        ['underline', 'none', 'line-through', 'inherit'].includes(part),
      );
      return line ? [['text-decoration-line', line]] : [];
    }
    default:
      return [[property, value]];
  }
}

function fourSides(value: string): string[] {
  const [top = value, right = top, bottom = top, left = right] = splitTopLevel(value, ' ');
  return [top, right, bottom, left];
}

function pair(value: string, first: string, second: string): Pairs {
  const [one = value, two = one] = splitTopLevel(value, ' ');
  return [
    [first, one],
    [second, two],
  ];
}

function expandBorder(
  where: string | undefined,
  what: string | undefined,
  value: string,
): Pairs {
  const sides = where ? (AXES[where] ?? [where]) : [...SIDES];
  if (what) {
    const values = where ? sides.map(() => value) : fourSides(value);
    return sides.map((side, index) => [`border-${side}-${what}`, values[index] ?? value]);
  }
  if (['unset', 'initial', 'inherit'].includes(value)) {
    return sides.flatMap((side) => [
      [`border-${side}-width`, '0px'] as [string, string],
      [`border-${side}-style`, 'none'] as [string, string],
    ]);
  }
  let width = '3px';
  let style = 'none';
  let color = 'currentcolor';
  for (const part of splitTopLevel(value, ' ')) {
    if (BORDER_STYLES.has(part)) style = part;
    else if (/^[\d.-]|^calc|^(thin|medium|thick)$/.test(part)) width = borderWidth(part);
    else color = part;
  }
  return sides.flatMap((side) => [
    [`border-${side}-width`, width] as [string, string],
    [`border-${side}-style`, style] as [string, string],
    [`border-${side}-color`, color] as [string, string],
  ]);
}

function borderWidth(part: string): string {
  if (part === 'thin') return '1px';
  if (part === 'medium') return '3px';
  if (part === 'thick') return '5px';
  return part;
}

function expandFont(value: string): Pairs {
  const properties = ['font-style', 'font-weight', 'font-size', 'line-height', 'font-family'];
  if (['inherit', 'initial', 'unset'].includes(value)) return properties.map((name) => [name, value]);
  const parts = splitTopLevel(value, ' ');
  const position = parts.findIndex((part) => /^[\d.]+(px|rem|em|%|pt)/.test(part));
  if (position === -1) return [];
  const [size = '', height] = splitTopLevel(parts[position] as string, '/');
  const before = parts.slice(0, position);
  const weight = before.find((part) => /^(bold|normal|\d{3})$/.test(part)) ?? 'normal';
  return [
    ['font-style', before.includes('italic') ? 'italic' : 'normal'],
    ['font-weight', weight],
    ['font-size', size],
    ['line-height', height ?? 'normal'],
    ['font-family', parts.slice(position + 1).join(' ')],
  ];
}

function expandFlex(value: string): Pairs {
  if (value === 'none') return flexParts('0', '0', 'auto');
  if (value === 'auto') return flexParts('1', '1', 'auto');
  if (value === 'initial') return flexParts('0', '1', 'auto');
  const numbers: string[] = [];
  let basis: string | undefined;
  for (const part of splitTopLevel(value, ' ')) {
    if (/^[\d.]+$/.test(part) && numbers.length < 2) numbers.push(part);
    else basis = part;
  }
  return flexParts(numbers[0] ?? '1', numbers[1] ?? '1', basis ?? '0%');
}

function flexParts(grow: string, shrink: string, basis: string): Pairs {
  return [
    ['flex-grow', grow],
    ['flex-shrink', shrink],
    ['flex-basis', basis],
  ];
}

function expandBackground(value: string): Pairs {
  if (/gradient\(|url\(/.test(value)) {
    return [
      ['background-image', value],
      ['background-color', 'transparent'],
    ];
  }
  const color = splitTopLevel(value, ' ').find(
    (part) => parseColor(part) || part === 'currentcolor' || part === 'inherit',
  );
  return [['background-color', color ?? 'transparent']];
}
