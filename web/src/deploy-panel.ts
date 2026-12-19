// Deployment by hand (spec: match-flow): the placing player's unplaced
// units, the picked unit, a click-to-place preview in formation, moving
// single previewed models, Place (Enter) and Escape. The rules decide:
// every preview is checked with checkOrder and only a preview the rules
// accept can be placed (ADR 0026).

import type { CheckResult, OrderJson, Point, Snapshot, UnitView } from './bridge-types';
import { playerText } from './format';
import { unitFormation } from './formation';
import { reasonText } from './orders';
import type { MatchStore } from './store';

/** The key a previewed model is picked by: "preview:3" for the unit's fourth model. */
export function previewKey(index: number): string {
  return `preview:${index}`;
}

function previewIndex(key: string): number | null {
  const m = /^preview:(\d+)$/.exec(key);
  return m ? Number(m[1]) : null;
}

/** What the scene draws for a deployment preview. */
export interface DeployPreview {
  unit: number;
  positions: Point[];
  refused: boolean;
  /** The previewed model picked to move on its own, if any. */
  picked: number | null;
}

export interface DeployInputOptions {
  panel: HTMLElement;
  store: MatchStore;
  /** Called when the preview or the picked unit changes, so the scene can redraw. */
  onChange?: () => void;
}

export class DeployInput {
  /** The unit the player picked; null means the first unplaced unit. */
  private chosen: number | null = null;
  /** Each previewed model's position, in model order, or null for no preview. */
  positions: Point[] | null = null;
  /** The previewed model picked to move on its own. */
  pickedModel: number | null = null;
  /** The rules' answer for the preview as it stands. */
  check: CheckResult | null = null;

  constructor(private readonly options: DeployInputOptions) {
    options.store.subscribe(() => {
      this.chosen = null;
      this.clear();
      this.changed();
    });
    this.render();
  }

  private get snapshot(): Snapshot {
    return this.options.store.snapshot;
  }

  /** Whether deployment is in progress, so clicks and keys come here. */
  get active(): boolean {
    return this.snapshot.phase === 'deploying' && this.snapshot.placing !== null;
  }

  /** The unit to place next: the one picked, or the first unplaced unit. */
  get pickedUnit(): number | null {
    const unplaced = this.snapshot.unplaced;
    return this.chosen !== null && unplaced.includes(this.chosen) ? this.chosen : (unplaced[0] ?? null);
  }

  /** The placing player's unplaced units, in list order. */
  get listed(): UnitView[] {
    return this.snapshot.unplaced.map((id) => this.snapshot.units.find((u) => u.id === id)!).filter(Boolean);
  }

  private order(): OrderJson | null {
    const unit = this.pickedUnit;
    const player = this.snapshot.placing;
    if (unit === null || player === null || !this.positions) return null;
    return { kind: 'place', player, unit, positions: this.positions };
  }

  get refused(): boolean {
    return this.positions !== null && this.check !== null && !this.check.ok;
  }

  preview(): DeployPreview | null {
    const unit = this.pickedUnit;
    if (unit === null || !this.positions) return null;
    return { unit, positions: this.positions, refused: this.refused, picked: this.pickedModel };
  }

  /** Picks which unplaced unit to place next; drops any preview of another unit. */
  pick(unit: number): void {
    if (!this.snapshot.unplaced.includes(unit) || unit === this.pickedUnit) return;
    this.chosen = unit;
    this.clear();
    this.changed();
  }

  /** A click on the table: moves the picked previewed model there, or previews the unit in formation around it. */
  clickSpot(at: Point): void {
    const unit = this.pickedUnit;
    if (!this.active || unit === null) return;
    if (this.positions && this.pickedModel !== null) {
      this.positions = this.positions.map((p, i) => (i === this.pickedModel ? at : p));
    } else {
      this.positions = unitFormation(this.snapshot, unit, at);
    }
    this.pickedModel = null;
    this.recheck();
  }

  /** A click on a model: picks a previewed model to move on its own. */
  clickModel(key: string): void {
    const index = previewIndex(key);
    if (!this.active || !this.positions || index === null || index >= this.positions.length) return;
    this.pickedModel = index;
    this.changed();
  }

  /** Escape: drops the preview; returns whether there was one. */
  cancel(): boolean {
    if (!this.positions) return false;
    this.clear();
    this.changed();
    return true;
  }

  /** Place or Enter: places the unit at the preview, only if the rules accept it. */
  confirm(): boolean {
    const order = this.order();
    if (!order || !this.check?.ok) return false;
    const result = this.options.store.apply(order);
    if (result.result === 'rejected') {
      this.check = { ok: false, reason: result.reason };
      this.changed();
      return false;
    }
    return true;
  }

  private recheck(): void {
    const order = this.order();
    this.check = order ? this.options.store.check(order) : null;
    this.changed();
  }

  private clear(): void {
    this.positions = null;
    this.pickedModel = null;
    this.check = null;
  }

  private changed(): void {
    this.render();
    this.options.onChange?.();
  }

  render(): void {
    const { panel } = this.options;
    const doc = panel.ownerDocument;
    panel.replaceChildren();
    panel.hidden = !this.active;
    if (!this.active) return;
    const s = this.snapshot;
    const heading = doc.createElement('h2');
    heading.dataset.placing = s.placing!;
    heading.textContent = `${playerText(s.placing!)} places a unit`;
    const list = doc.createElement('ul');
    list.className = 'unplaced';
    for (const u of this.listed) {
      const item = doc.createElement('li');
      const button = doc.createElement('button');
      button.type = 'button';
      button.dataset.unit = String(u.id);
      button.textContent = `${u.name} (${u.startingModels} ${u.startingModels === 1 ? 'model' : 'models'})`;
      if (u.id === this.pickedUnit) button.setAttribute('aria-pressed', 'true');
      button.addEventListener('click', () => this.pick(u.id));
      item.append(button);
      list.append(item);
    }
    const hint = doc.createElement('p');
    hint.className = 'hint';
    hint.textContent = this.positions
      ? this.pickedModel !== null
        ? 'Click a spot to move the picked model there.'
        : 'Click a previewed model, then a spot, to move it on its own. Click elsewhere to move the whole unit.'
      : 'Click the table to preview the picked unit there.';
    panel.append(heading, list, hint);
    if (this.refused) {
      const reason = doc.createElement('p');
      reason.className = 'refused';
      reason.setAttribute('role', 'status');
      // The rules' reason, with unit numbers given as names, as order input shows it.
      reason.textContent = `Refused: ${reasonText(this.check!.reason ?? '', s)}`;
      panel.append(reason);
    }
    const place = doc.createElement('button');
    place.type = 'button';
    place.dataset.action = 'place';
    place.textContent = 'Place (Enter)';
    place.disabled = !this.positions || !this.check?.ok;
    place.addEventListener('click', () => this.confirm());
    const cancel = doc.createElement('button');
    cancel.type = 'button';
    cancel.dataset.action = 'cancel-preview';
    cancel.textContent = 'Clear (Esc)';
    cancel.disabled = !this.positions;
    cancel.addEventListener('click', () => this.cancel());
    panel.append(place, cancel);
  }
}
