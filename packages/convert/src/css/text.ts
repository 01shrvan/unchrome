export function splitTopLevel(text: string, separator: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let current = '';
  for (const character of text) {
    if (character === '(') depth += 1;
    if (character === ')') depth -= 1;
    const matches = separator === ' ' ? /\s/.test(character) : character === separator;
    if (depth === 0 && matches) {
      parts.push(current.trim());
      current = '';
    } else {
      current += character;
    }
  }
  parts.push(current.trim());
  return parts.filter((part) => part !== '');
}

export function closingParenthesis(text: string, open: number): number {
  let depth = 0;
  for (let index = open; index < text.length; index += 1) {
    if (text[index] === '(') depth += 1;
    if (text[index] === ')') {
      depth -= 1;
      if (depth === 0) return index;
    }
  }
  return text.length;
}

export function replaceCalls(
  text: string,
  name: string,
  replace: (body: string) => string | undefined,
): string | undefined {
  let result = text;
  let from = 0;
  while (true) {
    const start = result.indexOf(`${name}(`, from);
    if (start < 0) return result;
    const open = start + name.length;
    const close = closingParenthesis(result, open);
    const replacement = replace(result.slice(open + 1, close));
    if (replacement === undefined) return undefined;
    result = result.slice(0, start) + replacement + result.slice(close + 1);
    from = start + replacement.length;
  }
}
