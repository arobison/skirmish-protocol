// Shows the problems that stopped a match from starting, in place of the
// battlefield.

import type { LoadProblem } from './bridge-types';

/** One problem as text: "map: zone b (player B): the zone ...". */
export function problemText(p: LoadProblem): string {
  return [p.file, ...p.location, p.message].join(': ');
}

export function showProblems(root: HTMLElement, problems: LoadProblem[]): void {
  const doc = root.ownerDocument;
  root.replaceChildren();
  const box = doc.createElement('div');
  box.className = 'notice problems';
  box.setAttribute('role', 'alert');
  const heading = doc.createElement('h1');
  heading.textContent = 'The match could not start';
  const list = doc.createElement('ul');
  for (const p of problems) {
    const item = doc.createElement('li');
    item.textContent = problemText(p);
    list.append(item);
  }
  box.append(heading, list);
  root.append(box);
}
