import { kebabCase } from '../rust/names.ts';

export interface IconUse {
  library: string;
  name: string;
  path: string;
}

const MODULES: Record<string, { library: string; clean: (name: string) => string }> = {
  '@primer/octicons-react': { library: 'octicons', clean: (name) => name.replace(/Icon$/, '') },
  'lucide-react': { library: 'lucide', clean: (name) => name.replace(/^Lucide(?=[A-Z])|Icon$/g, '') },
  '@radix-ui/react-icons': { library: 'radix', clean: (name) => name.replace(/Icon$/, '') },
  '@tabler/icons-react': { library: 'tabler', clean: (name) => name.replace(/^Icon/, '') },
  '@phosphor-icons/react': { library: 'phosphor', clean: (name) => name.replace(/Icon$/, '') },
};

export function iconFor(module: string, name: string): IconUse | undefined {
  const source = MODULES[module];
  if (source) {
    const file = kebabCase(source.clean(name)).replace(/-(\d+)/g, '-$1').replace(/([a-z])(\d)/g, '$1-$2');
    return { library: source.library, name: file, path: `icons/${file}.svg` };
  }
  if (module.startsWith('@heroicons/react') || module.startsWith('react-icons')) {
    const file = kebabCase(name.replace(/Icon$/, ''));
    return { library: module, name: file, path: `icons/${file}.svg` };
  }
  return undefined;
}
