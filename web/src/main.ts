// The page's entry point (index.html).

import { startPage } from './app';
import type { GpuLike } from './gpu';
import type { MatchStore } from './store';

const root = document.getElementById('app');
if (root) {
  // The match opened by startMatch, which showBattlefield then plays.
  let store: MatchStore | undefined;
  void startPage(root, {
    gpu: (navigator as Navigator & { gpu?: GpuLike }).gpu,
    startMatch: () =>
      import('./bridge').then(async (b) => {
        const opened = await b.openStarterMatch();
        if (opened.result === 'rejected') return opened;
        store = opened.store;
        return { result: 'started', snapshot: opened.store.snapshot };
      }),
    showBattlefield: (r) => import('./view').then((v) => v.showBattlefield(r, store!)),
  });
}
