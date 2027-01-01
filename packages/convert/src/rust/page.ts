import type { Style } from '../css/cascade.ts';
import { printStyle } from '../gpui/style.ts';
import type { Converter } from './converter.ts';

const SKIPPED = new Set(['width', 'height', 'min-height', 'cursor', 'display', 'overflow-x', 'overflow-y', 'position']);

export function printPage(converter: Converter): string {
  const styles = new Map<string, Style>();
  for (const cascade of converter.cascades) {
    const style: Style = new Map();
    for (const element of [cascade.body.parent, cascade.body]) {
      if (!element) continue;
      for (const [property, value] of cascade.compute(element).style) {
        if (!SKIPPED.has(property)) style.set(property, value);
      }
    }
    styles.set(cascade.theme.name, style);
  }
  const calls = printStyle({
    tokens: converter.tokens,
    styles,
    textColor: new Map(),
    fontSize: 16,
    asChange: false,
    dropped: () => {},
  }).join('');
  const names = ['App', 'Div', calls.includes('FontWeight') && 'FontWeight', 'div', calls.includes('px(') && 'px', calls.includes('relative(') && 'relative'];
  return `use gpui::prelude::*;
use gpui::{${names.filter((name) => name !== false).join(', ')}};

use super::theme::Theme;

pub fn page(cx: &App) -> Div {
    let theme = Theme::of(cx);
    div().size_full()${calls}
}
`.replace(calls.includes('theme.') ? /$^/ : /\n *let theme = Theme::of\(cx\);|\nuse super::theme::Theme;\n|cx(?=: &App)/g, (found) => (found === 'cx' ? '_cx' : ''));
}
