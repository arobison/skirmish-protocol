// Loads the wasm bridge (crates/web-bridge): the starter map and faction
// files (data/), and a match session per Start.

import mapFile from '../../data/maps/foundry-crossing.toml?raw';
import cinderHost from '../../data/factions/cinder-host.toml?raw';
import ninthBastion from '../../data/factions/ninth-bastion.toml?raw';
import type { FactionFile, LoadProblem, LoadResult, StartResult } from './bridge-types';
import { type MatchBridge, MatchStore } from './store';
import init, { MatchSession, loadFiles } from './wasm/web_bridge.js';

/** The starter factions, in the order the setup offers them. */
export const FACTION_FILES: FactionFile[] = [
  { file: 'ninth-bastion.toml', text: ninthBastion },
  { file: 'cinder-host.toml', text: cinderHost },
];

/** The wasm session behind the store's interface: JSON in, JSON out. */
function sessionBridge(session: MatchSession): MatchBridge {
  return {
    snapshot: () => JSON.parse(session.snapshot()),
    applyOrder: (order) => JSON.parse(session.applyOrder(JSON.stringify(order))),
    checkOrder: (order) => JSON.parse(session.checkOrder(JSON.stringify(order))),
    openActions: (unit) => JSON.parse(session.openActions(unit)),
    moveUsed: (unit, paths) => JSON.parse(session.moveUsed(unit, JSON.stringify(paths))),
    chargeNeeds: (unit, paths) => JSON.parse(session.chargeNeeds(unit, JSON.stringify(paths))),
    dispose: () => session.free(),
  };
}

/** Loads the wasm, then the starter map and factions: their names and the empty table, or every problem. */
export async function loadStarterFiles(): Promise<LoadResult> {
  await init();
  return JSON.parse(loadFiles(mapFile, JSON.stringify(FACTION_FILES))) as LoadResult;
}

/** Starts a match with player A's and player B's factions (indexes into FACTION_FILES) and a seed. */
export function startSession(a: number, b: number, seed: bigint): MatchStore | LoadProblem[] {
  try {
    const session = MatchSession.start(mapFile, FACTION_FILES[a]!.text, FACTION_FILES[b]!.text, seed);
    return new MatchStore(sessionBridge(session));
  } catch (rejected) {
    try {
      const result = JSON.parse(String(rejected)) as StartResult;
      if (result.result === 'rejected') return result.problems;
    } catch {
      // Not a rejection the bridge wrote, such as a panic: shown below as one problem.
    }
    return [{ file: 'match', location: [], message: String(rejected) }];
  }
}
