// The match bar (spec: match-flow): the round out of the round count, whose
// turn or placement it is with their faction, and both scores. Every value
// is the snapshot's; this file only formats.

import type { Owner, Snapshot } from './bridge-types';
import { playerText } from './format';

/** "Round 3 of 5", or "Deployment" before round 1. */
export function roundText(s: Snapshot): string {
  return s.phase === 'deploying' || s.round === 0 ? 'Deployment' : `Round ${s.round} of ${s.roundCount}`;
}

/** "Player B's turn (Cinder Host)", "Player A's placement (Ninth Bastion)", or "" when nobody acts. */
export function whoseText(s: Snapshot, factions: readonly [string, string]): string {
  const name = (o: Owner) => `${playerText(o)}'s`;
  const faction = (o: Owner) => factions[o === 'A' ? 0 : 1];
  if (s.placing) return `${name(s.placing)} placement (${faction(s.placing)})`;
  if (s.turn) return `${name(s.turn)} turn (${faction(s.turn)})`;
  return '';
}

/** "Player A 2", one per player. */
export function scoreTexts(s: Snapshot): [string, string] {
  return [`${playerText('A')} ${s.scores[0]}`, `${playerText('B')} ${s.scores[1]}`];
}

/** Draws the bar into `el`. Scores are shown from round 1. */
export function renderMatchBar(el: HTMLElement, s: Snapshot, factions: readonly [string, string]): void {
  const doc = el.ownerDocument;
  el.replaceChildren();
  const part = (cls: string, text: string) => {
    const span = doc.createElement('span');
    span.className = cls;
    span.textContent = text;
    el.append(span);
    return span;
  };
  part('round', roundText(s));
  part('whose', whoseText(s, factions));
  if (s.phase === 'playing' || s.phase === 'ended') {
    const [a, b] = scoreTexts(s);
    part('score', a).dataset.player = 'A';
    part('score', b).dataset.player = 'B';
  }
}
