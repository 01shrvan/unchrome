import { literal, literalText, NOTHING, type Value } from '../react/values.ts';
import { type Adapter, created, plan, type Use } from './plan.ts';

const FLEX = { display: 'flex', 'align-items': 'center' };

export const primer: Record<string, Adapter> = {
  Stack: (use) =>
    plan('div', use, {
      classes: known(use, 'prc-Stack-Stack-'),
      attributes: data(use, {
        gap: undefined,
        align: 'stretch',
        direction: 'vertical',
        justify: 'start',
        padding: 'none',
        wrap: 'nowrap',
      }),
    }),
  'Stack.Item': (use) =>
    plan('div', use, { classes: known(use, 'prc-Stack-StackItem-'), attributes: data(use, { grow: undefined, shrink: undefined }) }),
  Text: (use) =>
    plan(literalText(use.props.get('as')) ?? 'span', use, {
      classes: known(use, 'prc-Text-Text-'),
      attributes: data(use, { size: undefined, weight: undefined, whiteSpace: undefined }),
    }),
  Heading: (use) =>
    plan(literalText(use.props.get('as')) ?? 'h2', use, {
      classes: known(use, 'prc-Heading-Heading-'),
      attributes: data(use, { variant: undefined }),
    }),
  Link: (use) => plan('a', use, { classes: known(use, 'prc-Link-Link-') }),
  Label: (use) =>
    plan('span', use, {
      classes: known(use, 'prc-Label-Label-'),
      attributes: data(use, { size: 'small', variant: 'default' }),
    }),
  CounterLabel: (use) =>
    plan('span', use, {
      classes: known(use, 'prc-CounterLabel-CounterLabel-'),
      attributes: data(use, { variant: 'secondary' }),
    }),
  Button: (use) => {
    const leading = use.props.get('leadingVisual');
    const trailing = use.props.get('trailingVisual');
    const visual = (source: Value | undefined): Value[] =>
      source
        ? [created('span', [use.className('prc-Button-Visual-')], [iconFrom(source, use)], use.node)]
        : [];
    const label = created('span', [use.className('prc-Button-Label-')], use.children, use.node);
    return plan('button', use, {
      classes: known(use, 'prc-Button-ButtonBase-'),
      attributes: data(use, { size: 'medium', variant: 'default', block: undefined }),
      inline: { ...FLEX, 'justify-content': 'center' },
      children: [...visual(leading), label, ...visual(trailing)],
    });
  },
  IconButton: (use) => {
    const hidden = literalText(use.props.get('unsafeDisableTooltip')) === 'true';
    const label = use.props.get('aria-label');
    const title = use.props.get('title');
    return plan('button', use, {
      classes: known(use, 'prc-Button-ButtonBase-', 'prc-Button-IconButton-'),
      attributes: data(use, { size: 'medium', variant: 'default' }),
      inline: { ...FLEX, 'justify-content': 'center', 'align-content': 'normal' },
      tooltip: hidden ? title : (label ?? title),
      children: [iconFrom(use.props.get('icon') ?? NOTHING, use)],
    });
  },
  Tooltip: (use) => {
    const [child] = use.children;
    const text = use.props.get('text') ?? use.props.get('aria-label') ?? NOTHING;
    return child ? { kind: 'tooltip', text, child } : undefined;
  },
  Avatar: (use) => {
    const size = use.props.get('size') ?? literal(20);
    const pixels = literalText(size);
    return plan('img', use, {
      image: use.props.get('src') ?? NOTHING,
      classes: known(use, 'prc-Avatar-Avatar-'),
      attributes: new Map(use.props.has('square') ? [['data-square', use.props.get('square') as Value]] : []),
      inline: pixels ? { '--avatarSize-regular': `${pixels}px` } : {},
      size: pixels ? undefined : size,
      children: [],
    });
  },
  Truncate: (use) => {
    const width = literalText(use.props.get('maxWidth')) ?? '125';
    return plan('div', use, {
      classes: known(use, 'prc-Truncate-Truncate-'),
      inline: { '--truncate-max-width': /^\d+$/.test(width) ? `${width}px` : width, display: 'inline-block' },
    });
  },
  RelativeTime: (use) => ({ kind: 'values', items: [use.props.get('datetime') ?? use.props.get('date') ?? NOTHING] }),
  AnchoredOverlay: (use) => {
    use.skip('pop-up in <AnchoredOverlay>, only its button is drawn');
    const anchor = use.props.get('renderAnchor');
    const drawn = anchor?.kind === 'function' ? use.call(anchor, [{ kind: 'object', entries: new Map() }]) : undefined;
    return { kind: 'values', items: drawn ? [drawn] : [] };
  },
  ThemeProvider: (use) => ({ kind: 'values', items: use.children }),
  BaseStyles: (use) => ({ kind: 'values', items: use.children }),
};

function known(use: Use, ...prefixes: string[]): Value[] {
  return prefixes
    .map((prefix) => use.className(prefix))
    .filter((name) => name !== undefined)
    .map((name) => literal(name));
}

function data(use: Use, defaults: Record<string, string | undefined>): Map<string, Value> {
  const attributes = new Map<string, Value>();
  for (const [name, fallback] of Object.entries(defaults)) {
    const value = use.props.get(name) ?? (fallback === undefined ? undefined : literal(fallback));
    const attribute = `data-${name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`)}`;
    if (value) attributes.set(attribute, value);
  }
  return attributes;
}

function iconFrom(source: Value, use: Use): Value {
  if (source.kind === 'jsx' || source.kind === 'created') return source;
  return { kind: 'created', tag: source, props: new Map(), children: [], node: use.node };
}
