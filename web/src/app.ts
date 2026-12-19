// Boots the page: WebGPU check, then the files, then the match page or the
// problems. Its steps are passed in so tests can run it without a GPU or
// the wasm bridge.

import type { LoadProblem } from './bridge-types';
import { type GpuLike, hasUsableWebGpu, showNoWebGpu } from './gpu';
import { showProblems } from './problems';

/** Files the rules rejected, with every problem. */
export interface Rejected {
  result: 'rejected';
  problems: LoadProblem[];
}

export interface PageSteps<T extends { result: 'started' }> {
  /** `navigator.gpu`, if the browser has it. */
  gpu: GpuLike | undefined;
  /** Loads the files through the bridge. */
  startMatch: () => Promise<T | Rejected>;
  /** Draws the battlefield and the match setup into `root`. */
  showBattlefield: (root: HTMLElement, started: T) => Promise<void> | void;
}

export type PageOutcome = 'no-webgpu' | 'problems' | 'battlefield';

function isRejected<T>(r: T | Rejected): r is Rejected {
  return (r as { result: string }).result === 'rejected';
}

export async function startPage<T extends { result: 'started' }>(root: HTMLElement, steps: PageSteps<T>): Promise<PageOutcome> {
  if (!(await hasUsableWebGpu(steps.gpu))) {
    showNoWebGpu(root);
    return 'no-webgpu';
  }
  const result = await steps.startMatch();
  if (isRejected(result)) {
    showProblems(root, result.problems);
    return 'problems';
  }
  await steps.showBattlefield(root, result);
  return 'battlefield';
}
