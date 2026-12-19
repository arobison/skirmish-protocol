// The first-player roll (spec: match-flow): every attempt's dice, in order,
// and who places first. Shown from Start until the first placement.

import type { Snapshot } from './bridge-types';
import { playerText } from './format';

/** One line per attempt: "Player A 4, Player B 4: tie, rolled again". */
export function rollLines(rolls: readonly [number, number][]): string[] {
  return rolls.map(([a, b]) => `${playerText('A')} ${a}, ${playerText('B')} ${b}${a === b ? ': tie, rolled again' : ''}`);
}

/** Draws the roll into `el` from the snapshot's rolls and whose placement it is. */
export function renderRollBanner(el: HTMLElement, snapshot: Snapshot): void {
  const doc = el.ownerDocument;
  el.replaceChildren();
  const heading = doc.createElement('h2');
  heading.textContent = 'First-player roll';
  const list = doc.createElement('ul');
  for (const line of rollLines(snapshot.firstPlayerRolls)) {
    const item = doc.createElement('li');
    item.textContent = line;
    list.append(item);
  }
  el.append(heading, list);
  if (snapshot.placing) {
    const first = doc.createElement('p');
    first.dataset.first = snapshot.placing;
    first.textContent = `${playerText(snapshot.placing)} places first.`;
    el.append(first);
  }
}
