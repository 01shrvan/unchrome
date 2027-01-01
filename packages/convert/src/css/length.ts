export type Length =
  | { unit: 'px' | 'percent' | 'number' | 'viewport-height' | 'viewport-width'; value: number }
  | { unit: 'auto' };

interface Amount {
  px: number;
  percent: number;
  number: number;
  height: number;
  width: number;
}

const ROOT_FONT_SIZE = 16;
const TOKEN = /\s*(infinity|-?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?[a-z%]*|[a-z-]+\(|[()+*/,-])/iy;

export function parseLength(text: string, fontSize = ROOT_FONT_SIZE): Length | undefined {
  const value = text.trim().toLowerCase();
  if (value === 'auto') return { unit: 'auto' };
  if (value === 'max-content' || value === 'min-content' || value === 'fit-content') return undefined;
  const tokens = tokenize(value);
  if (!tokens) return undefined;
  const reader = { tokens, position: 0, fontSize };
  const amount = readSum(reader);
  if (!amount || reader.position !== tokens.length) return undefined;
  return classify(amount);
}

function classify(amount: Amount): Length | undefined {
  const used = (Object.keys(amount) as (keyof Amount)[]).filter((key) => amount[key] !== 0);
  if (used.length > 1) return undefined;
  const key = used[0];
  if (key === 'percent') return { unit: 'percent', value: amount.percent };
  if (key === 'number') return { unit: 'number', value: amount.number };
  if (key === 'height') return { unit: 'viewport-height', value: amount.height };
  if (key === 'width') return { unit: 'viewport-width', value: amount.width };
  return { unit: 'px', value: amount.px };
}

interface Reader {
  tokens: string[];
  position: number;
  fontSize: number;
}

function tokenize(text: string): string[] | undefined {
  const tokens: string[] = [];
  TOKEN.lastIndex = 0;
  while (TOKEN.lastIndex < text.length) {
    const start = TOKEN.lastIndex;
    const match = TOKEN.exec(text);
    if (!match?.[1]) return text.slice(start).trim() === '' ? tokens : undefined;
    const token = match[1];
    const previous = tokens.at(-1);
    const afterValue = previous !== undefined && /[\d%a-z)]$/i.test(previous);
    if (token.startsWith('-') && token.length > 1 && afterValue) {
      tokens.push('-', token.slice(1));
    } else {
      tokens.push(token);
    }
  }
  return tokens;
}

function readSum(reader: Reader): Amount | undefined {
  let total = readProduct(reader);
  while (total && ['+', '-'].includes(reader.tokens[reader.position] ?? '')) {
    const sign = reader.tokens[reader.position] === '-' ? -1 : 1;
    reader.position += 1;
    const next = readProduct(reader);
    if (!next) return undefined;
    total = combine(total, next, sign);
  }
  return total;
}

function readProduct(reader: Reader): Amount | undefined {
  let total = readValue(reader);
  while (total && ['*', '/'].includes(reader.tokens[reader.position] ?? '')) {
    const divide = reader.tokens[reader.position] === '/';
    reader.position += 1;
    const next = readValue(reader);
    if (!next) return undefined;
    if (divide) total = scale(total, 1 / next.number);
    else if (isNumber(next)) total = scale(total, next.number);
    else if (isNumber(total)) total = scale(next, total.number);
    else return undefined;
  }
  return total;
}

function readValue(reader: Reader): Amount | undefined {
  const token = reader.tokens[reader.position];
  if (token === undefined) return undefined;
  reader.position += 1;
  if (token === '-') {
    const value = readValue(reader);
    return value && scale(value, -1);
  }
  if (token.endsWith('(')) return readCall(reader, token.slice(0, -1));
  return readNumber(token, reader.fontSize);
}

function readCall(reader: Reader, name: string): Amount | undefined {
  const values: Amount[] = [];
  while (reader.tokens[reader.position] !== ')') {
    const value = readSum(reader);
    if (!value) return undefined;
    values.push(value);
    if (reader.tokens[reader.position] === ',') reader.position += 1;
    else if (reader.tokens[reader.position] !== ')') return undefined;
  }
  reader.position += 1;
  const [first, second, third] = values;
  if (name === '' || name === 'calc') return first;
  if (!values.every((value) => value.percent === 0)) return undefined;
  const sorted = [...values].sort((left, right) => left.px - right.px);
  if (name === 'min') return sorted[0];
  if (name === 'max') return sorted.at(-1);
  if (name === 'clamp' && first && second && third) {
    return fromPixels(Math.max(first.px, Math.min(second.px, third.px)));
  }
  return undefined;
}

function readNumber(token: string, fontSize: number): Amount | undefined {
  if (token === 'infinity') return { ...fromPixels(0), number: 1e6 };
  const match = /^(-?[\d.]+(?:e[+-]?\d+)?)([a-z%]*)$/.exec(token);
  if (!match) return undefined;
  const value = Number(match[1]);
  switch (match[2]) {
    case '':
      return { ...fromPixels(0), number: value };
    case 'px':
      return fromPixels(value);
    case 'rem':
      return fromPixels(value * ROOT_FONT_SIZE);
    case 'em':
      return fromPixels(value * fontSize);
    case 'ch':
      return fromPixels(value * fontSize * 0.5);
    case 'pt':
      return fromPixels((value * 4) / 3);
    case '%':
      return { ...fromPixels(0), percent: value };
    case 'vh':
    case 'dvh':
    case 'svh':
    case 'lvh':
      return { ...fromPixels(0), height: value };
    case 'vw':
    case 'dvw':
      return { ...fromPixels(0), width: value };
    default:
      return undefined;
  }
}

function fromPixels(px: number): Amount {
  return { px, percent: 0, number: 0, height: 0, width: 0 };
}

function isNumber(amount: Amount): boolean {
  return amount.px === 0 && amount.percent === 0 && amount.height === 0 && amount.width === 0;
}

function scale(amount: Amount, by: number): Amount {
  return {
    px: amount.px * by,
    percent: amount.percent * by,
    number: amount.number * by,
    height: amount.height * by,
    width: amount.width * by,
  };
}

function combine(left: Amount, right: Amount, sign: number): Amount {
  return {
    px: left.px + sign * right.px,
    percent: left.percent + sign * right.percent,
    number: left.number + sign * right.number,
    height: left.height + sign * right.height,
    width: left.width + sign * right.width,
  };
}
