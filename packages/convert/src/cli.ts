import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { parseArgs } from 'node:util';

import { convertScreens, rustFiles, type Settings } from './convert.ts';
import { printReport, summarize } from './report.ts';
import type { Converter } from './rust/converter.ts';

function main(): void {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      css: { type: 'string', multiple: true },
      out: { type: 'string' },
      settings: { type: 'string' },
      icons: { type: 'string', multiple: true, default: [] },
      rustfmt: { type: 'string', default: 'rustfmt' },
    },
  });
  const screens = positionals.map((name) => path.resolve(name).replaceAll('\\', '/'));
  if (screens.length === 0 || !values.css || !values.out) {
    console.error('Usage: unchrome <screen.tsx> --css <built.css> --out <folder> [--settings <file.json>] [--icons <library>=<folder>]');
    process.exitCode = 1;
    return;
  }

  const settings = values.settings
    ? (JSON.parse(fs.readFileSync(values.settings, 'utf8')) as Partial<Settings>)
    : {};
  const styles = values.css.map((name) => fs.readFileSync(name, 'utf8'));
  const converter = convertScreens(screens, styles, settings);

  const files = writeFiles(converter, values.out, screens);
  const folders = Object.fromEntries(values.icons.map((entry) => entry.split('=') as [string, string]));
  const missing = copyIcons(converter, values.out, folders);
  const formatted = spawnSync(values.rustfmt, ['--edition', '2024', ...files], { encoding: 'utf8' });
  if (formatted.status !== 0) console.error(`rustfmt: ${formatted.stderr || formatted.error?.message}`);

  const summary = summarize(converter);
  console.log(
    `${summary.components} components, ${summary.elements} elements. ${summary.notConverted} parts need a person, ${summary.droppedStyles} styles left out.`,
  );
  if (missing.length > 0) console.log(`Icons not found: ${missing.join(', ')}`);
}

function writeFiles(converter: Converter, out: string, screens: string[]): string[] {
  const source = path.join(out, 'src', 'screens');
  fs.mkdirSync(source, { recursive: true });
  const written: string[] = [];
  for (const [name, text] of rustFiles(converter)) {
    const file = path.join(source, `${name}.rs`);
    fs.writeFileSync(file, text);
    if (name !== 'mod') written.push(file);
  }
  const names = screens.map((screen) => path.basename(screen));
  fs.writeFileSync(path.join(out, 'report.md'), printReport(converter, names));
  return written;
}

function copyIcons(converter: Converter, out: string, folders: Record<string, string>): string[] {
  const target = path.join(out, 'assets');
  const missing: string[] = [];
  for (const icon of converter.icons.values()) {
    const folder = folders[icon.library];
    const names = [`${icon.name}-16.svg`, `${icon.name}.svg`];
    const found = names.map((name) => path.join(folder ?? '', name)).find((name) => folder && fs.existsSync(name));
    if (!found) {
      missing.push(`${icon.library}/${icon.name}`);
      continue;
    }
    fs.mkdirSync(path.dirname(path.join(target, icon.path)), { recursive: true });
    fs.copyFileSync(found, path.join(target, icon.path));
  }
  return missing;
}

main();
