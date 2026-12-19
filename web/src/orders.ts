// The order controls (spec: order-input): which unit can act, planning an
// order from clicks, its preview, Confirm and Cancel, End activation, Pass
// and the result line. Every rules answer (which actions and targets are
// open, whether a plan would be accepted and why not, Move used, the
// charge roll needed) is asked of the store, which asks the bridge; this
// file only plans, shows and formats (ADR 0026).

import type { CheckResult, ModelView, MoveUsed, OpenActions, Point, Snapshot, UnitView } from './bridge-types';
import { meters, metersText, modelKey, playerText } from './format';
import {
  type Plan,
  type PlanKind,
  type Starts,
  clickOwnModel,
  clickSpot,
  pickTarget,
  picksTarget,
  placesPaths,
  planOrder,
  planPaths,
  undoSegment,
  startPlan,
} from './plan';
import { describeEvents, unitName } from './result-line';
import type { MatchStore } from './store';

/** The unit actions, in the order their controls are shown. */
export const ACTIONS: { kind: PlanKind; label: string }[] = [
  { kind: 'move', label: 'Move' },
  { kind: 'charge', label: 'Charge' },
  { kind: 'shoot', label: 'Shoot' },
  { kind: 'fight', label: 'Fight' },
  { kind: 'withdraw', label: 'Withdraw' },
];

/** What the scene draws for a plan: each planned path from where its model stands. */
export interface PlanPreview {
  unit: number;
  paths: { model: number; from: Point; points: Point[] }[];
  refused: boolean;
}

/** The rules' reason with unit numbers given as names: "unit 2 is in combat" -> "Brutes is in combat". */
export function reasonText(reason: string, snapshot: Snapshot): string {
  return reason.replace(/\bunit (\d+)\b/g, (_, id: string) => unitName(snapshot, Number(id)));
}

/** "Player A's turn." */
function turnText(snapshot: Snapshot): string {
  return snapshot.turn ? `${playerText(snapshot.turn)}'s turn.` : '';
}

export interface OrderInputOptions {
  /** Where the result line, End activation and Pass are drawn. */
  bar: HTMLElement;
  /** Where the selected unit's order controls and its plan are drawn, beside its panel. */
  controls: HTMLElement;
  store: MatchStore;
  /** Called when the plan, its targets or its check change, so the scene can redraw. */
  onChange?: () => void;
}

export class OrderInput {
  selected: string | null = null;
  plan: Plan | null = null;
  /** The rules' answer for the plan as it stands, once it is complete enough to ask. */
  check: CheckResult | null = null;
  moveUsed: MoveUsed | null = null;
  chargeNeeds: number | null = null;
  /** A hint or refusal about the last click while planning. */
  message: string | null = null;
  /** What the last order did, or whose turn it is. */
  resultLine: string;
  private open: OpenActions | null = null;

  constructor(private readonly options: OrderInputOptions) {
    this.resultLine = turnText(options.store.snapshot);
    options.store.subscribe((snapshot, events) => {
      this.resultLine = describeEvents(events, snapshot);
      this.clearPlan();
      this.refreshOpen();
      this.changed();
    });
    this.render();
  }

  private get snapshot(): Snapshot {
    return this.options.store.snapshot;
  }

  get planning(): boolean {
    return this.plan !== null;
  }

  private modelOf(key: string | null): ModelView | undefined {
    return key == null ? undefined : this.snapshot.models.find((m) => modelKey(m) === key && m.onBattlefield);
  }

  private unitOf(id: number | undefined): UnitView | undefined {
    return id === undefined ? undefined : this.snapshot.units.find((u) => u.id === id);
  }

  /** The selected model's unit, if a standing model is selected. */
  get selectedUnit(): UnitView | undefined {
    return this.unitOf(this.modelOf(this.selected)?.unit);
  }

  /** Whether `unit` may be given orders now: its owner's turn, and it is acting or may activate. */
  private canOrder(unit: UnitView): boolean {
    const s = this.snapshot;
    if (s.turn !== unit.owner) return false;
    return s.activeUnit === null ? s.eligibleUnits.includes(unit.id) : s.activeUnit === unit.id;
  }

  /** Why the selected unit of the player whose turn it is gets no controls, or null. */
  get note(): string | null {
    const unit = this.selectedUnit;
    const s = this.snapshot;
    if (!unit || s.turn !== unit.owner || this.canOrder(unit)) return null;
    if (unit.activatedThisRound && s.activeUnit !== unit.id) return `${unit.name} has activated this round.`;
    if (s.activeUnit !== null) return `${unitName(s, s.activeUnit)}'s activation is in progress.`;
    return null;
  }

  /** Whether the order controls are shown for the selected unit. */
  get showsControls(): boolean {
    return this.open !== null;
  }

  private refreshOpen(): void {
    const unit = this.selectedUnit;
    this.open = unit && this.canOrder(unit) ? this.options.store.openActions(unit.id) : null;
  }

  /** Whether an action can be used now, as the rules say. */
  usable(kind: PlanKind): boolean {
    const open = this.open;
    if (!open) return false;
    switch (kind) {
      case 'move':
        return open.move;
      case 'charge':
        return open.charge;
      case 'withdraw':
        return open.withdraw;
      case 'shoot':
        return open.shoot.length > 0;
      case 'fight':
        return open.fight.length > 0;
    }
  }

  /** The enemy units marked as targets: those the rules open to the chosen shoot or fight. */
  get markedTargets(): number[] {
    if (!this.plan || !this.open) return [];
    if (this.plan.kind === 'shoot') return this.open.shoot;
    if (this.plan.kind === 'fight') return this.open.fight;
    return [];
  }

  /** Called when the selection changes (not while planning). */
  select(key: string | null): void {
    this.clearPlan();
    this.selected = key;
    this.refreshOpen();
    this.changed();
  }

  /** Starts planning `kind` for the selected unit, if the rules allow it now. */
  choose(kind: PlanKind): void {
    const model = this.modelOf(this.selected);
    const unit = this.selectedUnit;
    if (!model || !unit || !this.usable(kind)) return;
    this.clearPlan();
    this.plan = startPlan(kind, unit.id, unit.owner, model.index);
    this.update();
  }

  /** Where each standing model of the planning unit stands. */
  private starts(): Starts {
    const starts = new Map<number, Point>();
    if (!this.plan) return starts;
    for (const m of this.snapshot.models) {
      if (m.unit === this.plan.unit && m.onBattlefield && m.at) starts.set(m.index, m.at);
    }
    return starts;
  }

  /** A click on a model while planning: a target, or one of the unit's own models to place alone. */
  clickModel(key: string): void {
    const plan = this.plan;
    const model = this.modelOf(key);
    const unit = this.unitOf(model?.unit);
    if (!plan || !model || !unit) return;
    this.message = null;
    if (picksTarget(plan)) {
      if (unit.owner === plan.player) {
        this.message = 'Click a model of an enemy unit.';
      } else if (plan.kind === 'charge' || this.markedTargets.includes(unit.id)) {
        this.plan = pickTarget(plan, unit.id);
      } else {
        const kind = plan.kind === 'fight' ? 'fight' : 'shoot';
        const check = this.options.store.check({
          kind: 'act',
          player: plan.player,
          unit: plan.unit,
          action: { kind, target: unit.id },
        });
        const why = check.reason ? reasonText(check.reason, this.snapshot) : 'the rules refuse it';
        this.message = `Can't ${kind} ${unit.name}: ${why}.`;
      }
    } else if (placesPaths(plan) && model.unit === plan.unit) {
      this.plan = clickOwnModel(plan, model.index);
      this.message = 'Click where this model goes.';
    }
    this.update();
  }

  /** A click on a spot of the table or a terrain piece while planning. */
  clickSpot(spot: Point, shift: boolean): void {
    const plan = this.plan;
    if (!plan) return;
    this.message = null;
    if (placesPaths(plan)) this.plan = clickSpot(plan, spot, shift);
    else if (plan.kind === 'charge') this.message = 'Click a model of the enemy unit to charge first.';
    this.update();
  }

  /** Whether the plan has a segment to take back. */
  get canUndoSegment(): boolean {
    const plan = this.plan;
    return plan !== null && placesPaths(plan) && plan.end !== null;
  }

  /** Takes back the last segment of the planned path. Returns whether there was one. */
  undoSegment(): boolean {
    const plan = this.plan;
    if (!plan || !this.canUndoSegment) return false;
    this.message = null;
    this.plan = undoSegment(plan);
    this.update();
    return true;
  }

  /** Asks the rules about the plan as it stands, then redraws. */
  private update(): void {
    const plan = this.plan;
    this.check = null;
    this.moveUsed = null;
    this.chargeNeeds = null;
    if (plan) {
      const { store } = this.options;
      const starts = this.starts();
      const order = planOrder(plan, starts);
      if (order) this.check = store.check(order);
      const paths = placesPaths(plan) ? planPaths(plan, starts) : [];
      if (paths.length > 0) {
        this.moveUsed = store.moveUsed(plan.unit, paths);
        if (plan.kind === 'charge') this.chargeNeeds = store.chargeNeeds(plan.unit, paths);
      }
    }
    this.changed();
  }

  /** Whether the plan can be confirmed: the rules would accept it. */
  get canConfirm(): boolean {
    return this.check?.ok === true;
  }

  /** What the scene draws for the plan, or null. */
  preview(): PlanPreview | null {
    const plan = this.plan;
    if (!plan || !placesPaths(plan)) return null;
    const starts = this.starts();
    const paths = planPaths(plan, starts).map((p) => ({ ...p, from: starts.get(p.model)! }));
    return { unit: plan.unit, paths, refused: this.check !== null && !this.check.ok };
  }

  /** Sends the plan's order, if the rules would accept it. Returns whether it was sent. */
  confirm(): boolean {
    const plan = this.plan;
    if (!plan || !this.canConfirm) return false;
    const order = planOrder(plan, this.starts());
    if (!order) return false;
    const result = this.options.store.apply(order);
    if (result.result === 'rejected') {
      this.check = { ok: false, reason: result.reason };
      this.changed();
      return false;
    }
    return true;
  }

  /** Drops the plan, keeping the selection. Returns whether there was one. */
  cancel(): boolean {
    if (!this.plan) return false;
    this.clearPlan();
    this.changed();
    return true;
  }

  /** Ends the activation in progress. */
  endActivation(): void {
    const s = this.snapshot;
    if (!s.turn || s.activeUnit === null) return;
    this.cancel();
    this.options.store.apply({ kind: 'endActivation', player: s.turn });
  }

  /** Passes the turn, when no activation is in progress. */
  pass(): void {
    const s = this.snapshot;
    if (!s.turn || s.activeUnit !== null) return;
    this.cancel();
    this.options.store.apply({ kind: 'pass', player: s.turn });
  }

  private clearPlan(): void {
    this.plan = null;
    this.check = null;
    this.moveUsed = null;
    this.chargeNeeds = null;
    this.message = null;
  }

  private changed(): void {
    this.render();
    this.options.onChange?.();
  }

  /** The plan's lines of text, in the order shown. */
  planLines(): { text: string; className: string }[] {
    const plan = this.plan;
    if (!plan) return [];
    const lines: { text: string; className: string }[] = [];
    const help = (text: string) => lines.push({ text, className: 'plan-help' });
    if (picksTarget(plan)) {
      help(plan.kind === 'charge' ? 'Click a model of the enemy unit to charge.' : 'Click a model of a marked enemy unit.');
    } else if (placesPaths(plan)) {
      help('Click where the unit goes. Shift-click adds a bend. Click one of its models, then a spot, to place it alone.');
    }
    if (plan.target !== null) lines.push({ text: `Target: ${unitName(this.snapshot, plan.target)}.`, className: 'plan-target' });
    if (this.moveUsed) {
      lines.push({
        text: `Move used: ${meters(this.moveUsed.used)} of ${metersText(this.moveUsed.of)}`,
        className: 'plan-cost',
      });
    }
    if (this.chargeNeeds !== null) {
      lines.push({ text: `The charge needs ${this.chargeNeeds} or more.`, className: 'plan-charge' });
    }
    if (this.check && !this.check.ok) {
      const reason = reasonText(this.check.reason ?? 'the rules refuse it', this.snapshot);
      lines.push({ text: `Refused: ${reason}.`, className: 'plan-refused' });
    }
    if (this.message) lines.push({ text: this.message, className: 'plan-message' });
    return lines;
  }

  render(): void {
    const { bar, controls } = this.options;
    const doc = bar.ownerDocument;
    const button = (label: string, title: string, onClick: () => void, data: Record<string, string>) => {
      const b = doc.createElement('button');
      b.type = 'button';
      b.textContent = label;
      b.title = title;
      for (const [k, v] of Object.entries(data)) b.dataset[k] = v;
      b.addEventListener('click', onClick);
      return b;
    };
    const p = (text: string, className: string) => {
      const e = doc.createElement('p');
      e.className = className;
      e.textContent = text;
      return e;
    };
    bar.replaceChildren();
    controls.replaceChildren();

    const s = this.snapshot;
    bar.append(p(this.resultLine, 'result-line'));
    if (s.turn && s.activeUnit !== null) {
      bar.append(button('End activation', 'End the activation in progress', () => this.endActivation(), { order: 'end' }));
    }
    if (s.turn && s.activeUnit === null) {
      bar.append(button('Pass', `Pass ${playerText(s.turn)}'s turn`, () => this.pass(), { order: 'pass' }));
    }

    const note = this.note;
    controls.hidden = !this.open && !note;
    if (controls.hidden) return;
    const section = controls;
    if (note) section.append(p(note, 'order-note'));
    if (this.open) {
      const unit = this.selectedUnit!;
      section.append(p(`Orders for ${unit.name}`, 'order-title'));
      const actions = doc.createElement('div');
      actions.className = 'order-buttons';
      for (const { kind, label } of ACTIONS) {
        const b = button(label, `Plan a ${label.toLowerCase()} for ${unit.name}`, () => this.choose(kind), { action: kind });
        b.disabled = !this.usable(kind);
        b.setAttribute('aria-pressed', String(this.plan?.kind === kind));
        actions.append(b);
      }
      section.append(actions);
    }
    if (this.plan) {
      const plan = doc.createElement('div');
      plan.className = this.check && !this.check.ok ? 'plan refused' : 'plan';
      for (const line of this.planLines()) plan.append(p(line.text, line.className));
      const confirm = button('Confirm (Enter)', 'Give this order', () => this.confirm(), { plan: 'confirm' });
      confirm.disabled = !this.canConfirm;
      if (placesPaths(this.plan)) {
        const undo = button('Undo segment (Backspace)', 'Take back the last segment of the path', () => this.undoSegment(), {
          plan: 'undo-segment',
        });
        undo.disabled = !this.canUndoSegment;
        plan.append(undo);
      }
      plan.append(confirm, button('Cancel (Esc)', 'Drop this plan', () => this.cancel(), { plan: 'cancel' }));
      section.append(plan);
    }
  }
}
