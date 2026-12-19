// The round summary (spec: match-flow): after a round is scored, who
// controlled each objective for it and what each player scored in it,
// until the next order is given or the summary is closed.

import type { Owner, ScoringView, Snapshot } from './bridge-types';
import { playerText } from './format';

/** The summary's lines: heading, one per objective, then the points. */
export function summaryLines(s: Snapshot, scoring: ScoringView): { heading: string; control: string[]; points: string[] } {
  return {
    heading: `Round ${scoring.round} scored`,
    control: scoring.control.map((who, i) => `${s.objectives[i]?.name ?? ''}: ${who ? playerText(who) : 'nobody'}`),
    points: (['A', 'B'] as Owner[]).map((o, i) => `${playerText(o)} +${scoring.gained[i]}`),
  };
}

export class RoundSummary {
  /** The round the summary was last shown for. */
  private shownRound: number | null = null;

  constructor(private readonly el: HTMLElement) {
    el.hidden = true;
  }

  get shown(): boolean {
    return !this.el.hidden;
  }

  /** Starts a match: no round has been scored yet. */
  reset(s: Snapshot): void {
    this.shownRound = s.lastScoring?.round ?? null;
    this.close();
  }

  /** After an accepted order: shows a newly scored round, or closes the summary. */
  update(s: Snapshot): void {
    const scoring = s.lastScoring;
    if (!scoring || scoring.round === this.shownRound) {
      this.close();
      return;
    }
    this.shownRound = scoring.round;
    this.render(s, scoring);
  }

  close(): void {
    this.el.hidden = true;
  }

  private render(s: Snapshot, scoring: ScoringView): void {
    const doc = this.el.ownerDocument;
    const lines = summaryLines(s, scoring);
    const heading = doc.createElement('h2');
    heading.textContent = lines.heading;
    const list = (items: string[], cls: string) => {
      const ul = doc.createElement('ul');
      ul.className = cls;
      for (const text of items) {
        const li = doc.createElement('li');
        li.textContent = text;
        ul.append(li);
      }
      return ul;
    };
    const close = doc.createElement('button');
    close.type = 'button';
    close.dataset.action = 'close-summary';
    close.textContent = 'Close';
    close.addEventListener('click', () => this.close());
    this.el.replaceChildren(heading, list(lines.control, 'control'), list(lines.points, 'points'), close);
    this.el.hidden = false;
  }
}
