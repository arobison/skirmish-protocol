// One line saying what an order did, from the events the rules returned
// (spec: order-input). Formatting only: every number is from an event.

import type { EventJson, Snapshot, TotalsJson } from './bridge-types';
import { playerText } from './format';

function count(n: number, one: string, many: string): string {
  return `${n} ${n === 1 ? one : many}`;
}

/** An attack's totals: "4 hits, 3 harmed, 2 failed saves, 1 model destroyed". */
export function totalsText(t: TotalsJson): string {
  return [
    count(t.hits, 'hit', 'hits'),
    `${t.harms} harmed`,
    count(t.failedSaves, 'failed save', 'failed saves'),
    `${count(t.modelsDestroyed, 'model', 'models')} destroyed`,
  ].join(', ');
}

/** A unit's name, from its id. */
export function unitName(snapshot: Snapshot, id: number): string {
  return snapshot.units.find((u) => u.id === id)?.name ?? `Unit ${id}`;
}

/** What `events` say happened, as one line. `snapshot` gives the unit names. */
export function describeEvents(events: EventJson[], snapshot: Snapshot): string {
  const name = (id: number) => unitName(snapshot, id);
  // Only the last turn handover is told: the turn as it now stands.
  let lastTurn = -1;
  events.forEach((e, i) => {
    if (e.kind === 'turnStarted') lastTurn = i;
  });
  const parts: string[] = [];
  let withdrawing = false;
  events.forEach((e, i) => {
    switch (e.kind) {
      case 'actionTaken':
        withdrawing = e.action.kind === 'withdraw';
        break;
      case 'unitMoved':
        // A landed charge's move is told by its charge roll.
        if (!events.some((c) => c.kind === 'chargeRolled')) {
          parts.push(`${name(e.unit)} ${withdrawing ? 'withdrew' : 'moved'}.`);
        }
        break;
      case 'chargeRolled':
        parts.push(
          `${name(e.unit)}'s charge at ${name(e.target)} rolled ${e.total} and ${e.landed ? 'landed' : 'failed'}.`,
        );
        break;
      case 'fight':
        parts.push(`${name(e.attacker)} fought ${name(e.defender)}: ${totalsText(e.strikes.totals)}.`);
        if (e.strikeBack) parts.push(`${name(e.defender)} struck back: ${totalsText(e.strikeBack.totals)}.`);
        break;
      case 'unitShot':
        parts.push(`${name(e.unit)} shot ${name(e.target)}: ${totalsText(e.volley.totals)}.`);
        break;
      case 'unitDestroyed':
        parts.push(`${name(e.unit)} was destroyed.`);
        break;
      case 'passed':
        parts.push(
          e.automatic
            ? `${playerText(e.player)} has no unit left to activate and passed.`
            : `${playerText(e.player)} passed.`,
        );
        break;
      case 'roundEnded':
        parts.push(`Round ${e.round} ended.`);
        break;
      case 'roundStarted':
        parts.push(`Round ${e.round} began.`);
        break;
      case 'turnStarted':
        if (i === lastTurn) parts.push(`${playerText(e.player)}'s turn.`);
        break;
      case 'matchEnded':
        parts.push(e.winner ? `${playerText(e.winner)} wins the match.` : 'The match ended with no winner.');
        break;
      default:
        break;
    }
  });
  return parts.join(' ');
}
