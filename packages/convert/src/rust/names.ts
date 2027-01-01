const KEYWORDS = new Set(
  'as async await box break const continue crate dyn else enum extern false final fn for if impl in let loop match mod move mut override priv pub ref return self static struct super trait true try type typeof unsafe unsized use virtual where while yield'.split(
    ' ',
  ),
);

export function words(text: string): string[] {
  return text
    .replace(/([a-z\d])([A-Z])/g, '$1 $2')
    .replace(/([A-Z]+)([A-Z][a-z])/g, '$1 $2')
    .split(/[^A-Za-z\d]+/)
    .filter((word) => word !== '')
    .map((word) => word.toLowerCase());
}

export function snakeCase(text: string): string {
  const name = words(text).join('_') || 'value';
  if (name === 'type') return 'kind';
  if (KEYWORDS.has(name)) return `${name}_value`;
  return /^\d/.test(name) ? `value_${name}` : name;
}

export function pascalCase(text: string): string {
  const name = words(text)
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join('');
  return /^\d/.test(name) ? `Value${name}` : name || 'Value';
}

export function kebabCase(text: string): string {
  return words(text).join('-') || 'element';
}

export function quoted(text: string): string {
  const escaped = text
    .replaceAll('\\', '\\\\')
    .replaceAll('"', '\\"')
    .replaceAll('\n', '\\n')
    .replaceAll('\r', '');
  return `"${escaped}"`;
}

export function decimal(value: number): string {
  const rounded = Math.round(value * 10000) / 10000;
  return Number.isInteger(rounded) ? `${rounded}.` : String(rounded);
}
