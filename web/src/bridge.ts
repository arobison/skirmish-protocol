// Loads the wasm bridge (crates/web-bridge) and starts the starter match.
// Until match flow (#70) exists the page always loads the starter map with
// the Ninth Bastion as player A and the Cinder Host as player B.

import mapFile from '../../data/maps/foundry-crossing.toml?raw';
import armyA from '../../data/factions/ninth-bastion.toml?raw';
import armyB from '../../data/factions/cinder-host.toml?raw';
import type { StartResult } from './bridge-types';
import init, { startMatch } from './wasm/web_bridge.js';

export async function startStarterMatch(): Promise<StartResult> {
  await init();
  return JSON.parse(startMatch(mapFile, armyA, armyB)) as StartResult;
}
