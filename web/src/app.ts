// Boots the page: WebGPU check, then the match, then the battlefield or
// the problems. Its steps are passed in so tests can run it without a GPU
// or the wasm bridge.

import type { Snapshot, StartResult } from './bridge-types';
import { type GpuLike, hasUsableWebGpu, showNoWebGpu } from './gpu';
import { showProblems } from './problems';

export interface PageSteps {
  /** `navigator.gpu`, if the browser has it. */
  gpu: GpuLike | undefined;
  /** Starts the match through the bridge. */
  startMatch: () => Promise<StartResult>;
  /** Draws the battlefield into `root`. */
  showBattlefield: (root: HTMLElement, snapshot: Snapshot) => Promise<void> | void;
}

export type PageOutcome = 'no-webgpu' | 'problems' | 'battlefield';

export async function startPage(root: HTMLElement, steps: PageSteps): Promise<PageOutcome> {
  if (!(await hasUsableWebGpu(steps.gpu))) {
    showNoWebGpu(root);
    return 'no-webgpu';
  }
  const result = await steps.startMatch();
  if (result.result === 'rejected') {
    showProblems(root, result.problems);
    return 'problems';
  }
  await steps.showBattlefield(root, result.snapshot);
  return 'battlefield';
}
