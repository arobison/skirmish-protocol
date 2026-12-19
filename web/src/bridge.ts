// Loads the wasm bridge (crates/web-bridge) and opens the starter match.
// Until match flow (#70) exists the page always loads the starter map with
// the Ninth Bastion as player A and the Cinder Host as player B.

import mapFile from '../../data/maps/foundry-crossing.toml?raw';
import armyA from '../../data/factions/ninth-bastion.toml?raw';
import armyB from '../../data/factions/cinder-host.toml?raw';
import type { StartResult } from './bridge-types';
import { type MatchBridge, MatchStore } from './store';
import init, { type MatchSession, openMatch } from './wasm/web_bridge.js';

/** The wasm session behind the store's interface: JSON in, JSON out. */
function sessionBridge(session: MatchSession): MatchBridge {
  return {
    snapshot: () => JSON.parse(session.snapshot()),
    applyOrder: (order) => JSON.parse(session.applyOrder(JSON.stringify(order))),
    checkOrder: (order) => JSON.parse(session.checkOrder(JSON.stringify(order))),
    openActions: (unit) => JSON.parse(session.openActions(unit)),
    moveUsed: (unit, paths) => JSON.parse(session.moveUsed(unit, JSON.stringify(paths))),
    chargeNeeds: (unit, paths) => JSON.parse(session.chargeNeeds(unit, JSON.stringify(paths))),
  };
}

export type OpenResult = { result: 'started'; store: MatchStore } | Extract<StartResult, { result: 'rejected' }>;

/**
 * Opens the starter match. The dice of its orders get a fresh seed each
 * time the page loads; the layout is the same every time.
 */
export async function openStarterMatch(): Promise<OpenResult> {
  await init();
  const seed = crypto.getRandomValues(new Uint32Array(1))[0]!;
  try {
    const session = openMatch(mapFile, armyA, armyB, seed);
    return { result: 'started', store: new MatchStore(sessionBridge(session)) };
  } catch (rejected) {
    return JSON.parse(String(rejected)) as OpenResult;
  }
}
