// The end screen (spec: match-flow): the winner or no winner, why the match
// ended, both final scores, and New match. The result and its reason come
// from the snapshot; this file only words them.

import type { Owner, ResultView, Snapshot } from './bridge-types';
import { playerText } from './format';

function other(o: Owner): Owner {
  return o === 'A' ? 'B' : 'A';
}

/** The result in words. */
export function resultText(r: ResultView): string {
  switch (r.reason) {
    case 'score':
      return r.winner
        ? `${playerText(r.winner)} wins on score after ${r.round} rounds.`
        : `No winner: the scores are level after ${r.round} rounds.`;
    case 'wipeout':
      return r.winner
        ? `${playerText(r.winner)} wins by destroying all of ${playerText(other(r.winner))}'s units in round ${r.round}.`
        : 'No winner.';
    case 'bothWipedOut':
      return 'No winner: both armies were destroyed.';
  }
}

/** Draws the end screen into `el`, or hides it while there is no result. */
export function renderEndScreen(el: HTMLElement, s: Snapshot, onNewMatch: () => void): void {
  const doc = el.ownerDocument;
  el.hidden = s.result === null;
  if (!s.result) {
    el.replaceChildren();
    return;
  }
  const heading = doc.createElement('h1');
  heading.textContent = 'Match over';
  const result = doc.createElement('p');
  result.className = 'result';
  result.textContent = resultText(s.result);
  const scores = doc.createElement('p');
  scores.className = 'final-scores';
  scores.textContent = `Final scores: ${playerText('A')} ${s.scores[0]}, ${playerText('B')} ${s.scores[1]}`;
  const again = doc.createElement('button');
  again.type = 'button';
  again.dataset.action = 'new-match';
  again.textContent = 'New match';
  again.addEventListener('click', () => onNewMatch());
  el.replaceChildren(heading, result, scores, again);
}
