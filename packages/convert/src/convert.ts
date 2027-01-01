import type { Theme } from './css/cascade.ts';
import { Stylesheet } from './css/stylesheet.ts';
import { Project } from './react/project.ts';
import { Converter } from './rust/converter.ts';
import { printPage } from './rust/page.ts';
import { SUPPORT } from './rust/support.ts';

export interface Settings {
  themes: Theme[];
  window: { width: number; height: number };
}

const STANDARD: Settings = {
  themes: [
    { name: 'light', mode: 'light', classes: ['light'], attributes: { 'data-theme': 'light' } },
    { name: 'dark', mode: 'dark', classes: ['dark'], attributes: { 'data-theme': 'dark' } },
  ],
  window: { width: 1200, height: 800 },
};

export function convertScreens(screens: string[], styles: string[], given: Partial<Settings> = {}): Converter {
  const settings = { ...STANDARD, ...given };
  const project = new Project(screens);
  const converter = new Converter(project, new Stylesheet(styles), settings.themes, settings.window);
  for (const screen of screens) {
    for (const component of project.components(project.file(screen))) converter.start(component);
  }
  return converter;
}

export function rustFiles(converter: Converter): Map<string, string> {
  const files = new Map<string, string>([['page', printPage(converter)]]);
  for (const component of converter.finished()) files.set(component.module, component.code);
  files.set('support', SUPPORT);
  files.set('theme', converter.tokens.print());
  const modules = [...files.keys()].sort().map((name) => `pub mod ${name};`);
  files.set('mod', `#![allow(dead_code)]\n\n${modules.join('\n')}\n`);
  return files;
}
