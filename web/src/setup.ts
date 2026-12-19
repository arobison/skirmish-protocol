// The match setup (spec: match-flow): a faction choice for each player and
// Start. Nothing is rolled or placed until Start is pressed.

import type { Owner } from './bridge-types';
import { playerText } from './format';

/** Which faction each player picked: an index into the faction list, player A's first. */
export type Picks = [number, number];

/** The first faction for player A and the second for player B (the only one, if there is one). */
export function defaultPicks(factions: readonly string[]): Picks {
  return [0, Math.min(1, factions.length - 1)];
}

/** A seed for a match's dice: 64 random bits. */
export type SeedSource = () => bigint;

export const randomSeed: SeedSource = () => crypto.getRandomValues(new BigUint64Array(1))[0]!;

/** A seed from `source` that differs from `previous`: drawn again until it does. */
export function nextSeed(source: SeedSource, previous: bigint | null): bigint {
  let seed = source();
  while (seed === previous) seed = source();
  return seed;
}

export interface SetupOptions {
  factions: readonly string[];
  picks: Picks;
  roundCount: number;
  onPick: (picks: Picks) => void;
  onStart: () => void;
}

/** Draws the setup into `el`. */
export function renderSetup(el: HTMLElement, o: SetupOptions): void {
  const doc = el.ownerDocument;
  el.replaceChildren();
  const heading = doc.createElement('h1');
  heading.textContent = 'New match';
  el.append(heading);
  (['A', 'B'] as Owner[]).forEach((owner, i) => {
    const label = doc.createElement('label');
    label.textContent = `${playerText(owner)} `;
    const select = doc.createElement('select');
    select.dataset.player = owner;
    o.factions.forEach((name, f) => {
      const option = doc.createElement('option');
      option.value = String(f);
      option.textContent = name;
      select.append(option);
    });
    select.value = String(o.picks[i]);
    select.addEventListener('change', () => {
      const picks: Picks = [...o.picks];
      picks[i] = Number(select.value);
      o.onPick(picks);
    });
    label.append(select);
    el.append(label);
  });
  const rounds = doc.createElement('p');
  rounds.textContent = `${o.roundCount} rounds. Players share this screen and take turns.`;
  const start = doc.createElement('button');
  start.type = 'button';
  start.dataset.action = 'start';
  start.textContent = 'Start';
  start.addEventListener('click', () => o.onStart());
  el.append(rounds, start);
}
