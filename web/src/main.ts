// The page's entry point (index.html).

import { startPage } from './app';
import type { GpuLike } from './gpu';

const root = document.getElementById('app');
if (root) {
  void startPage(root, {
    gpu: (navigator as Navigator & { gpu?: GpuLike }).gpu,
    startMatch: () => import('./bridge').then((b) => b.startStarterMatch()),
    showBattlefield: (r, snapshot) => import('./view').then((v) => v.showBattlefield(r, snapshot)),
  });
}
