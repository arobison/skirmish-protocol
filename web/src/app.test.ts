// @vitest-environment happy-dom
import { describe, expect, test, vi } from 'vitest';
import { startPage } from './app';
import type { StartResult } from './bridge-types';
import { NO_WEBGPU_MESSAGE } from './gpu';
import { snapshot } from './test-fixtures';

function page() {
  const root = document.createElement('div');
  document.body.replaceChildren(root);
  const startMatch = vi.fn(async (): Promise<StartResult> => ({ result: 'started', snapshot: snapshot() }));
  const showBattlefield = vi.fn();
  return { root, startMatch, showBattlefield };
}

function expectNamesTheBrowsers(text: string) {
  for (const browser of ['Chrome', 'Edge', 'Safari', 'Firefox']) expect(text).toContain(browser);
}

describe('WebGPU check', () => {
  // Scenario: Browser without WebGPU
  test('browser without WebGPU', async () => {
    const { root, startMatch, showBattlefield } = page();
    const outcome = await startPage(root, { gpu: undefined, startMatch, showBattlefield });
    expect(outcome).toBe('no-webgpu');
    expect(root.textContent).toBe(NO_WEBGPU_MESSAGE);
    expectNamesTheBrowsers(root.textContent!);
    expect(showBattlefield).not.toHaveBeenCalled();
    expect(root.querySelector('canvas')).toBeNull();
  });

  // Scenario: WebGPU with no usable adapter
  test('WebGPU with no usable adapter', async () => {
    const { root, startMatch, showBattlefield } = page();
    const gpu = { requestAdapter: vi.fn(async () => null) };
    const outcome = await startPage(root, { gpu, startMatch, showBattlefield });
    expect(gpu.requestAdapter).toHaveBeenCalled();
    expect(outcome).toBe('no-webgpu');
    expect(root.textContent).toBe(NO_WEBGPU_MESSAGE);
    expectNamesTheBrowsers(root.textContent!);
    expect(showBattlefield).not.toHaveBeenCalled();
  });

  test('a usable adapter draws the battlefield', async () => {
    const { root, startMatch, showBattlefield } = page();
    const gpu = { requestAdapter: async () => ({}) };
    expect(await startPage(root, { gpu, startMatch, showBattlefield })).toBe('battlefield');
    expect(showBattlefield).toHaveBeenCalledOnce();
  });
});

describe('load problems', () => {
  test('the page lists every problem the bridge reports instead of the battlefield', async () => {
    const { root, showBattlefield } = page();
    const startMatch = async (): Promise<StartResult> => ({
      result: 'rejected',
      problems: [
        { file: 'map', location: ['zone b (player B)'], message: 'the zone reaches past the battlefield edge' },
        { file: "player A's army", location: ['unit "Line Squad"', 'model entry 1'], message: 'unknown field "resilence"' },
        { file: "player A's army", location: ['unit "Empty Team"'], message: 'the unit has no models' },
      ],
    });
    const gpu = { requestAdapter: async () => ({}) };
    expect(await startPage(root, { gpu, startMatch, showBattlefield })).toBe('problems');
    expect(showBattlefield).not.toHaveBeenCalled();
    const items = [...root.querySelectorAll('li')].map((li) => li.textContent);
    expect(items).toEqual([
      'map: zone b (player B): the zone reaches past the battlefield edge',
      `player A's army: unit "Line Squad": model entry 1: unknown field "resilence"`,
      `player A's army: unit "Empty Team": the unit has no models`,
    ]);
  });
});
