import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { before, describe, test } from 'node:test';

import { convertScreens, rustFiles } from '../src/convert.ts';
import { printReport } from '../src/report.ts';
import type { Converter } from '../src/rust/converter.ts';

const folder = path.join(import.meta.dirname, 'fixture').replaceAll('\\', '/');

describe('a Tailwind screen that is not from Gitify', () => {
  let converter: Converter;
  let files: Map<string, string>;
  const file = (name: string) => (files.get(name) ?? '').replace(/\s+/g, '');
  const has = (name: string, code: string) => {
    assert.ok(file(name).includes(code.replace(/\s+/g, '')), `${code}\n\nnot in\n\n${files.get(name)}`);
  };

  before(() => {
    converter = convertScreens([`${folder}/tasks.tsx`], [fs.readFileSync(`${folder}/styles.css`, 'utf8')]);
    files = rustFiles(converter);
  });

  test('writes one file for each component', () => {
    assert.deepEqual([...files.keys()].sort(), ['button', 'mod', 'page', 'support', 'tasks', 'theme']);
  });

  test('turns what the component reads into typed fields', () => {
    has('tasks', 'pub tasks: Vec<TasksTask>,');
    has('tasks', 'pub owner: SharedString,');
    has('tasks', 'pub on_add: Action,');
    has('tasks', 'pub title: SharedString,');
    has('tasks', 'pub is_done: bool,');
    has('tasks', 'pub tags: Vec<SharedString>,');
  });

  test('keeps the empty state and the list', () => {
    has('tasks', '.child("Nothing to do")');
    has('tasks', '.into_iter().enumerate().map(|(index, task)|');
  });

  test('keeps conditional and hover styles', () => {
    has('tasks', '.when(task.is_done, |this| this.opacity(0.5))');
    has('tasks', '.group_hover("group", |style| style.opacity(1.))');
  });

  test('keeps styled words inside one line of text', () => {
    has('tasks', '.child(line([span("Tasks for "), span(self.owner).font_weight(FontWeight::BOLD)');
  });

  test('uses the icon of the library the app uses', () => {
    assert.ok([...converter.icons.keys()].includes('icons/trash-2.svg'));
  });

  test('turns style variants into a match or a condition', () => {
    has('button', '"outline" =>');
    has('button', '.h_8()');
    has('button', '.h_9()');
    has('button', '.border_1().border_color(theme.border)');
  });

  test('takes colours from the stylesheet for both themes', () => {
    has('theme', 'pub primary: Hsla,');
    has('theme', 'primary: rgba(0x171717ff).into(),');
    has('theme', 'primary: rgba(0xe5e5e5ff).into(),');
  });

  test('follows the window size', () => {
    has('tasks', '.hidden()');
  });

  test('lists what it could not convert', () => {
    const report = printReport(converter, ['tasks.tsx']);
    assert.match(report, /useEffect runs code when the screen changes \| `.*tasks\.tsx:\d+`/);
    assert.match(report, /<input> needs a native version/);
  });

  test('writes no comments', () => {
    for (const [name, code] of files) assert.doesNotMatch(code, /(^|\s)\/\//, name);
  });
});
