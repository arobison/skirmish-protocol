// Live objective control (spec: match-flow): over each objective, who
// would control it if the round ended now, with both players' model
// counts. The counts and the controller come from the snapshot (the rules'
// own count); scene-side, view.ts hangs each label over its objective.

import type { ObjectiveControl, Snapshot } from './bridge-types';
import { playerText } from './format';

/** "Center: Player A, 3 to 2" or "North: nobody, 2 to 2". */
export function controlText(name: string, control: ObjectiveControl): string {
  const who = control.controller ? playerText(control.controller) : 'nobody';
  return `${name}: ${who}, ${control.counts[0]} to ${control.counts[1]}`;
}

/** One label element per objective, updated in place after every order. */
export class ObjectiveLabels {
  readonly elements: HTMLElement[];

  constructor(doc: Document, private readonly names: readonly string[]) {
    this.elements = names.map(() => {
      const el = doc.createElement('div');
      el.className = 'objective-label';
      el.hidden = true;
      return el;
    });
  }

  /** Shows each objective's control while a match is in progress; hides the labels otherwise. */
  update(s: Snapshot): void {
    const live = s.phase === 'deploying' || s.phase === 'playing';
    this.elements.forEach((el, i) => {
      const control = s.control[i];
      el.hidden = !live || !control;
      if (!control || el.hidden) return;
      el.textContent = controlText(this.names[i] ?? '', control);
      el.dataset.controller = control.controller ?? 'none';
    });
  }
}
