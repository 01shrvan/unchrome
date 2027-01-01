import type { Attribute, Node, Pseudo, Selector } from 'postcss-selector-parser';

export interface StyledElement {
  tag: string;
  classes: string[];
  attributes: Record<string, string>;
  inline?: Record<string, string>;
  parent?: StyledElement | undefined;
  outside?: boolean;
}

export interface Interaction {
  self: ReadonlySet<string>;
  ancestors: ReadonlySet<string>;
}

interface Match {
  subject: StyledElement;
  interaction: Interaction;
  onAncestor: (element: StyledElement, compound: Node[]) => void;
}

const STATES = new Set([
  ':hover',
  ':active',
  ':focus',
  ':focus-visible',
  ':focus-within',
  ':disabled',
  ':checked',
]);

export function specificity(selector: Selector): number {
  let total = 0;
  for (const node of selector.nodes) {
    if (node.type === 'id') total += 10000;
    else if (node.type === 'class' || node.type === 'attribute') total += 100;
    else if (node.type === 'tag') total += 1;
    else if (node.type === 'pseudo') total += pseudoSpecificity(node);
  }
  return total;
}

function pseudoSpecificity(node: Pseudo): number {
  if (node.value === ':where') return 0;
  if (node.value.startsWith('::')) return 1;
  if ([':is', ':not', ':has', ':matches'].includes(node.value)) {
    return Math.max(0, ...node.nodes.map(specificity));
  }
  return 100;
}

export function matches(
  selector: Selector,
  subject: StyledElement,
  interaction: Interaction,
  onAncestor: (element: StyledElement, compound: Node[]) => void = () => {},
): boolean {
  return matchesAt(selector, subject, { subject, interaction, onAncestor });
}

function matchesAt(selector: Selector, element: StyledElement, match: Match): boolean {
  const compounds: Node[][] = [[]];
  const combinators: string[] = [];
  for (const node of selector.nodes) {
    if (node.type === 'combinator') {
      combinators.push(node.value.trim() || ' ');
      compounds.push([]);
    } else {
      compounds.at(-1)?.push(node);
    }
  }
  return matchesFrom(compounds, combinators, compounds.length - 1, element, match);
}

function matchesFrom(
  compounds: Node[][],
  combinators: string[],
  position: number,
  element: StyledElement,
  match: Match,
): boolean {
  const compound = compounds[position] ?? [];
  if (!matchesCompound(compound, element, match)) return false;
  if (position === 0) return true;

  const combinator = combinators[position - 1];
  if (combinator === '>') {
    const parent = element.parent;
    if (!parent || parent.outside) return false;
    return matchesFrom(compounds, combinators, position - 1, parent, match);
  }
  if (combinator !== ' ') return false;
  for (let ancestor = element.parent; ancestor; ancestor = ancestor.parent) {
    if (matchesFrom(compounds, combinators, position - 1, ancestor, match)) return true;
  }
  return false;
}

function matchesCompound(compound: Node[], element: StyledElement, match: Match): boolean {
  const matched = compound.every((node) => matchesNode(node, element, match));
  if (matched && element !== match.subject && compound.some(isState)) {
    match.onAncestor(element, compound);
  }
  return matched;
}

function isState(node: Node): boolean {
  return node.type === 'pseudo' && STATES.has(node.value);
}

function matchesNode(node: Node, element: StyledElement, match: Match): boolean {
  switch (node.type) {
    case 'universal':
      return true;
    case 'tag':
      return !element.outside && node.value.toLowerCase() === element.tag;
    case 'class':
      if (element.outside) return /^(group|peer)(\/|$)/.test(node.value);
      return element.classes.includes(node.value);
    case 'attribute':
      return !element.outside && matchesAttribute(node, element);
    case 'pseudo':
      return matchesPseudo(node, element, match);
    default:
      return false;
  }
}

function matchesAttribute(node: Attribute, element: StyledElement): boolean {
  const actual = element.attributes[node.attribute];
  if (actual === undefined) return false;
  const expected = node.value ?? '';
  switch (node.operator) {
    case undefined:
      return true;
    case '=':
      return actual === expected;
    case '~=':
      return actual.split(/\s+/).includes(expected);
    case '^=':
      return actual.startsWith(expected);
    case '$=':
      return actual.endsWith(expected);
    case '*=':
      return actual.includes(expected);
    default:
      return false;
  }
}

function matchesPseudo(node: Pseudo, element: StyledElement, match: Match): boolean {
  if (node.value.startsWith('::')) return false;
  if (STATES.has(node.value)) {
    const active = element === match.subject ? match.interaction.self : match.interaction.ancestors;
    return active.has(node.value.slice(1));
  }
  switch (node.value) {
    case ':is':
    case ':where':
    case ':matches':
      return node.nodes.some((inner) => matchesAt(inner, element, match));
    case ':not':
      return !node.nodes.some((inner) => matchesAt(inner, element, match));
    case ':root':
      return element.tag === 'html';
    case ':host':
    case ':link':
      return false;
    case ':enabled':
      return true;
    default:
      return false;
  }
}
