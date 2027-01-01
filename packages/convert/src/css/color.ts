import { splitTopLevel } from './text.ts';

export interface Color {
  red: number;
  green: number;
  blue: number;
  alpha: number;
}

const NAMED: Record<string, string> = {
  black: '#000',
  white: '#fff',
  red: '#f00',
  green: '#008000',
  blue: '#00f',
  yellow: '#ff0',
  orange: '#ffa500',
  purple: '#800080',
  gray: '#808080',
  grey: '#808080',
  silver: '#c0c0c0',
  transparent: '#0000',
};

export function parseColor(text: string): Color | undefined {
  const value = text.trim().toLowerCase();
  const named = NAMED[value];
  if (named) return parseHex(named);
  if (value.startsWith('#')) return parseHex(value);

  const call = /^([a-z-]+)\((.*)\)$/s.exec(value);
  if (!call) return undefined;
  const [, name = '', body = ''] = call;
  if (name === 'color-mix') return parseMix(body);

  const [channels, alpha] = readChannels(body);
  if (channels.length < 3) return undefined;
  const [first = '', second = '', third = ''] = channels;

  switch (name) {
    case 'rgb':
    case 'rgba':
      return {
        red: scaled(first, 255) / 255,
        green: scaled(second, 255) / 255,
        blue: scaled(third, 255) / 255,
        alpha,
      };
    case 'hsl':
    case 'hsla':
      return fromHsl(degrees(first), scaled(second, 1), scaled(third, 1), alpha);
    case 'oklab':
      return fromOklab(scaled(first, 1), scaled(second, 0.4), scaled(third, 0.4), alpha);
    case 'oklch': {
      const angle = (degrees(third) * Math.PI) / 180;
      const chroma = scaled(second, 0.4);
      return fromOklab(scaled(first, 1), chroma * Math.cos(angle), chroma * Math.sin(angle), alpha);
    }
    default:
      return undefined;
  }
}

export function sameColor(left: Color, right: Color): boolean {
  return hexDigits(left) === hexDigits(right);
}

export function hexDigits(color: Color): string {
  return [color.red, color.green, color.blue, color.alpha]
    .map((channel) =>
      Math.round(Math.min(1, Math.max(0, channel)) * 255)
        .toString(16)
        .padStart(2, '0'),
    )
    .join('');
}

function parseHex(text: string): Color | undefined {
  let digits = text.slice(1);
  if (!/^[0-9a-f]+$/.test(digits)) return undefined;
  if (digits.length === 3 || digits.length === 4) {
    digits = [...digits].map((digit) => digit + digit).join('');
  }
  if (digits.length === 6) digits += 'ff';
  if (digits.length !== 8) return undefined;
  const channel = (start: number) => Number.parseInt(digits.slice(start, start + 2), 16) / 255;
  return { red: channel(0), green: channel(2), blue: channel(4), alpha: channel(6) };
}

function parseMix(body: string): Color | undefined {
  const [space = '', first = '', second = ''] = splitTopLevel(body, ',');
  const left = readMixPart(first);
  const right = readMixPart(second);
  if (!left || !right) return undefined;

  let leftShare = left.share;
  let rightShare = right.share;
  if (leftShare === undefined && rightShare === undefined) leftShare = 0.5;
  if (leftShare === undefined) leftShare = 1 - (rightShare ?? 0);
  if (rightShare === undefined) rightShare = 1 - leftShare;

  const total = leftShare + rightShare || 1;
  const weight = leftShare / total;
  const alpha = left.color.alpha * weight + right.color.alpha * (1 - weight);
  const usesOklab = space.includes('ok');
  const from = usesOklab ? toOklab(left.color) : toTriple(left.color);
  const to = usesOklab ? toOklab(right.color) : toTriple(right.color);
  const mixed = from.map((channel, index) => {
    const sum =
      channel * left.color.alpha * weight + (to[index] ?? 0) * right.color.alpha * (1 - weight);
    return alpha === 0 ? 0 : sum / alpha;
  });
  const [first1 = 0, second1 = 0, third1 = 0] = mixed;
  const scaledAlpha = alpha * Math.min(1, total);
  return usesOklab
    ? fromOklab(first1, second1, third1, scaledAlpha)
    : { red: first1, green: second1, blue: third1, alpha: scaledAlpha };
}

function readMixPart(text: string): { color: Color; share: number | undefined } | undefined {
  const share = /(-?[\d.]+)%\s*$|^\s*(-?[\d.]+)%/.exec(text);
  const color = parseColor(share ? text.replace(share[0], '') : text);
  if (!color) return undefined;
  const amount = share?.[1] ?? share?.[2];
  return { color, share: amount === undefined ? undefined : Number(amount) / 100 };
}

function readChannels(body: string): [string[], number] {
  const [main = '', slash] = splitTopLevel(body, '/');
  const channels = main.includes(',') ? splitTopLevel(main, ',') : splitTopLevel(main, ' ');
  const alphaText = slash ?? channels[3];
  return [channels.slice(0, 3), alphaText === undefined ? 1 : scaled(alphaText, 1)];
}

function scaled(text: string, whole: number): number {
  const trimmed = text.trim();
  if (trimmed === 'none') return 0;
  return trimmed.endsWith('%')
    ? (Number.parseFloat(trimmed) / 100) * whole
    : Number.parseFloat(trimmed);
}

function degrees(text: string): number {
  return text.trim() === 'none' ? 0 : Number.parseFloat(text);
}

function toTriple(color: Color): number[] {
  return [color.red, color.green, color.blue];
}

function fromHsl(hue: number, saturation: number, lightness: number, alpha: number): Color {
  const amount = saturation * Math.min(lightness, 1 - lightness);
  const channel = (offset: number) => {
    const position = (offset + hue / 30) % 12;
    return lightness - amount * Math.max(-1, Math.min(position - 3, 9 - position, 1));
  };
  return { red: channel(0), green: channel(8), blue: channel(4), alpha };
}

function toLinear(channel: number): number {
  return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
}

function fromLinear(channel: number): number {
  return channel <= 0.0031308 ? channel * 12.92 : 1.055 * channel ** (1 / 2.4) - 0.055;
}

function toOklab(color: Color): number[] {
  const red = toLinear(color.red);
  const green = toLinear(color.green);
  const blue = toLinear(color.blue);
  const long = Math.cbrt(0.4122214708 * red + 0.5363325363 * green + 0.0514459929 * blue);
  const medium = Math.cbrt(0.2119034982 * red + 0.6806995451 * green + 0.1073969566 * blue);
  const short = Math.cbrt(0.0883024619 * red + 0.2817188376 * green + 0.6299787005 * blue);
  return [
    0.2104542553 * long + 0.793617785 * medium - 0.0040720468 * short,
    1.9779984951 * long - 2.428592205 * medium + 0.4505937099 * short,
    0.0259040371 * long + 0.7827717662 * medium - 0.808675766 * short,
  ];
}

function fromOklab(lightness: number, a: number, b: number, alpha: number): Color {
  const long = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const medium = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const short = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return {
    red: fromLinear(4.0767416621 * long - 3.3077115913 * medium + 0.2309699292 * short),
    green: fromLinear(-1.2684380046 * long + 2.6097574011 * medium - 0.3413193965 * short),
    blue: fromLinear(-0.0041960863 * long - 0.7034186147 * medium + 1.707614701 * short),
    alpha,
  };
}
