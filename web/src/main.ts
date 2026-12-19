// The page's entry point (index.html).

import { startPage } from './app';
import type { Snapshot } from './bridge-types';
import type { GpuLike } from './gpu';

const root = document.getElementById('app');
if (root) {
  void startPage(root, {
    gpu: (navigator as Navigator & { gpu?: GpuLike }).gpu,
    startMatch: () =>
      import('./bridge').then(async (b) => {
        const loaded = await b.loadStarterFiles();
        if (loaded.result === 'rejected') return loaded;
        return { result: 'started' as const, factions: loaded.factions, table: loaded.table as Snapshot };
      }),
    showBattlefield: (r, files) =>
      Promise.all([import('./view'), import('./bridge')]).then(([v, b]) =>
        v.showMatchPage(r, { factions: files.factions, table: files.table, start: b.startSession }),
      ),
  });
}
