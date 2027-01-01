import assert from 'node:assert/strict';
import { test } from 'node:test';

import { Cascade } from '../src/css/cascade.ts';
import { hexDigits, parseColor } from '../src/css/color.ts';
import { parseLength } from '../src/css/length.ts';
import type { StyledElement } from '../src/css/selector.ts';
import { Stylesheet } from '../src/css/stylesheet.ts';

const DARK = { name: 'dark', mode: 'dark' as const, classes: ['dark'], attributes: {} };
const LIGHT = { name: 'light', mode: 'light' as const, classes: [], attributes: {} };

function cascade(css: string, theme: typeof DARK | typeof LIGHT = LIGHT): { cascade: Cascade; outside: StyledElement } {
  const outside: StyledElement = { tag: '', classes: [], attributes: {}, outside: true };
  return { cascade: new Cascade(new Stylesheet([css]), theme, { width: 800, height: 600 }, outside), outside };
}

function styleOf(css: string, classes: string[], property: string, theme?: typeof DARK | typeof LIGHT) {
  const made = cascade(css, theme);
  const element = { tag: 'div', classes, attributes: {}, parent: made.outside };
  return made.cascade.compute(element).style.get(property)?.value;
}

test('the more specific rule wins, whatever the order', () => {
  assert.equal(styleOf('.a.b { opacity: 1 } .a { opacity: 0 }', ['a', 'b'], 'opacity'), '1');
});

test('a later layer wins over an earlier one', () => {
  const css = '@layer one, two; @layer two { .a { opacity: 1 } } @layer one { .a.a { opacity: 0 } }';
  assert.equal(styleOf(css, ['a'], 'opacity'), '1');
});

test('important wins over everything else', () => {
  assert.equal(styleOf('.a { opacity: 1 !important } .a.a { opacity: 0 }', ['a'], 'opacity'), '1');
});

test('variables follow the theme', () => {
  const css = ':root { --ink: #111111 } .dark { --ink: #eeeeee } .a { color: var(--ink) }';
  assert.equal(styleOf(css, ['a'], 'color'), '#111111');
  assert.equal(styleOf(css, ['a'], 'color', DARK), '#eeeeee');
});

test('rules for other window sizes are left out', () => {
  const css = '.a { opacity: 1 } @media (width >= 60rem) { .a { opacity: 0 } }';
  assert.equal(styleOf(css, ['a'], 'opacity'), '1');
});

test('reads the colour formats Tailwind and Primer write', () => {
  const digits = (text: string) => {
    const color = parseColor(text);
    return color && hexDigits(color);
  };
  assert.equal(digits('#0d1117'), digits('rgb(13, 17, 23)'));
  assert.equal(digits('oklch(1 0 0)'), digits('#ffffff'));
  assert.equal(digits('color-mix(in srgb, #ffffff 50%, transparent)'), digits('rgb(255 255 255 / 50%)'));
});

test('font: inherit clears the browser font of a button', () => {
  const made = cascade('button { font: inherit }');
  const button = { tag: 'button', classes: [], attributes: {}, parent: made.outside };
  assert.equal(made.cascade.compute(button).style.get('font-size'), undefined);
});

test('works out lengths', () => {
  assert.deepEqual(parseLength('calc(0.25rem * 4)'), { unit: 'px', value: 16 });
});
