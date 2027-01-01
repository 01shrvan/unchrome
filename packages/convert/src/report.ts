import type { Converter } from './rust/converter.ts';
import { describe, rustType } from './rust/fields.ts';

export interface Summary {
  components: number;
  elements: number;
  inputs: number;
  notConverted: number;
  droppedStyles: number;
}

export function summarize(converter: Converter): Summary {
  const components = converter.finished();
  return {
    components: components.length,
    elements: components.reduce((total, component) => total + component.elements, 0),
    inputs: converter.entries.reduce((total, component) => total + component.fields.length, 0),
    notConverted: converter.evaluator.skipped.length,
    droppedStyles: converter.droppedStyles.length,
  };
}

export function printReport(converter: Converter, entries: string[]): string {
  const summary = summarize(converter);
  const lines = [
    `# What was converted from ${entries.join(', ')}`,
    '',
    '| | |',
    '|---|---|',
    `| Components converted | ${summary.components} |`,
    `| Elements converted | ${summary.elements} |`,
    `| Parts that need a person | ${summary.notConverted} |`,
    `| Styles GPUI has no match for | ${summary.droppedStyles} |`,
    `| Values the app has to supply | ${summary.inputs} |`,
    '',
    '## Needs a person',
    '',
  ];
  if (summary.notConverted === 0) lines.push('Nothing.', '');
  for (const skipped of converter.evaluator.skipped) {
    lines.push(`- ${skipped.what} | \`${skipped.file}:${skipped.line}\``);
  }
  for (const note of converter.notes.keys()) lines.push(`- ${note}`);
  if (converter.evaluator.translated > 0) lines.push('- translations: the default text of each label was used');
  lines.push('', '## Styles left out', '');
  if (summary.droppedStyles === 0) lines.push('None.');
  for (const style of converter.droppedStyles) {
    lines.push(`- \`${style.property}: ${shorten(style.value)}\` | \`${style.file}:${style.line}\``);
  }
  lines.push('', '## Values the app has to supply', '');
  for (const component of converter.entries) {
    if (component.fields.length === 0) continue;
    lines.push(`### ${component.name}`, '', '| Field | Type | In the original |', '|---|---|---|');
    for (const field of component.fields) {
      lines.push(`| \`${field.name}\` | \`${rustType(field)}\` | \`${shorten(describe(field)).replaceAll('|', '\\|')}\` |`);
    }
    lines.push('');
  }
  return `${lines.join('\n').trimEnd()}\n`;
}

function shorten(text: string): string {
  return text.length > 90 ? `${text.slice(0, 87)}...` : text;
}
