// A match on the page from setup to result (spec: match-flow): setup, the
// first-player roll, deployment, the match bar, live objective labels, the
// round summary and the end screen, around one MatchStore per match. Plain
// DOM and no GPU, so tests drive it; view.ts draws the scene beside it.

import type { LoadProblem, Snapshot } from './bridge-types';
import type { OrderRouting } from './controller';
import { DeployInput } from './deploy-panel';
import { renderEndScreen } from './end-screen';
import { renderMatchBar } from './match-bar';
import { ObjectiveLabels } from './objective-labels';
import { OrderInput } from './orders';
import { problemText } from './problems';
import { renderRollBanner } from './roll-banner';
import { RoundSummary } from './round-summary';
import { type Picks, type SeedSource, defaultPicks, nextSeed, randomSeed, renderSetup } from './setup';
import type { MatchStore } from './store';

/** Starts a match with player A's and player B's faction (indexes) and a seed: its store, or why it can't start. */
export type StartSession = (a: number, b: number, seed: bigint) => MatchStore | LoadProblem[];

/** Where each part of the HUD is drawn. */
export interface FlowElements {
  setup: HTMLElement;
  banner: HTMLElement;
  deploy: HTMLElement;
  matchBar: HTMLElement;
  /** The order-input bar: what the last order did, End activation and Pass. */
  turnBar: HTMLElement;
  /** The selected unit's order controls. */
  unitOrders: HTMLElement;
  summary: HTMLElement;
  endScreen: HTMLElement;
}

export interface MatchFlowOptions {
  elements: FlowElements;
  /** The faction names, in file order. */
  factions: readonly string[];
  /** The table with no match on it, from the files. */
  table: Snapshot;
  start: StartSession;
  seeds?: SeedSource;
  /** Called when the match on the table changes: a new match, an accepted order, or back to setup. */
  onSnapshot?: (snapshot: Snapshot) => void;
  /** Called when a plan, a preview or a selection changes, so the scene can redraw them. */
  onChange?: () => void;
}

export class MatchFlow {
  store: MatchStore | null = null;
  orders: OrderInput | null = null;
  deploy: DeployInput | null = null;
  picks: Picks;
  /** The seed of the match started last. */
  lastSeed: bigint | null = null;
  readonly labels: ObjectiveLabels;
  readonly summary: RoundSummary;

  constructor(private readonly options: MatchFlowOptions) {
    this.picks = defaultPicks(options.factions);
    const doc = options.elements.setup.ownerDocument;
    this.labels = new ObjectiveLabels(
      doc,
      options.table.objectives.map((o) => o.name),
    );
    this.summary = new RoundSummary(options.elements.summary);
    this.showSetup();
  }

  /** The match as it stands, or the empty table during setup. */
  get snapshot(): Snapshot {
    return this.store?.snapshot ?? this.options.table;
  }

  /** Player A's and player B's faction names. */
  get factionNames(): [string, string] {
    return [this.options.factions[this.picks[0]] ?? '', this.options.factions[this.picks[1]] ?? ''];
  }

  private showSetup(problems: LoadProblem[] = []): void {
    const { elements } = this.options;
    elements.setup.hidden = false;
    renderSetup(elements.setup, {
      factions: this.options.factions,
      picks: this.picks,
      roundCount: this.options.table.roundCount,
      onPick: (picks) => {
        this.picks = picks;
        this.showSetup();
      },
      onStart: () => this.startMatch(),
    });
    if (problems.length > 0) {
      const list = elements.setup.ownerDocument.createElement('ul');
      list.className = 'problems';
      list.setAttribute('role', 'alert');
      for (const p of problems) {
        const item = elements.setup.ownerDocument.createElement('li');
        item.textContent = problemText(p);
        list.append(item);
      }
      elements.setup.append(list);
    }
    for (const el of [elements.banner, elements.deploy, elements.matchBar, elements.turnBar, elements.unitOrders, elements.endScreen]) {
      el.hidden = true;
      el.replaceChildren();
    }
    this.summary.close();
    this.labels.update(this.options.table);
  }

  /** Start: a new seed, a new match with the picked factions, then deployment. */
  startMatch(): void {
    const seed = nextSeed(this.options.seeds ?? randomSeed, this.lastSeed);
    const started = this.options.start(this.picks[0], this.picks[1], seed);
    if (Array.isArray(started)) {
      this.showSetup(started);
      return;
    }
    this.lastSeed = seed;
    this.store = started;
    const { elements } = this.options;
    elements.setup.hidden = true;
    const onChange = () => this.options.onChange?.();
    this.deploy = new DeployInput({ panel: elements.deploy, store: started, onChange });
    this.orders = new OrderInput({ bar: elements.turnBar, controls: elements.unitOrders, store: started, onChange });
    renderRollBanner(elements.banner, started.snapshot);
    elements.banner.hidden = false;
    this.summary.reset(started.snapshot);
    started.subscribe((s) => {
      // The roll is shown until the first placement.
      elements.banner.hidden = true;
      this.summary.update(s);
      this.refresh(s);
    });
    this.refresh(started.snapshot);
  }

  /** New match: ends this match and shows the setup again with the same picks. */
  newMatch(): void {
    this.store?.dispose();
    this.store = null;
    this.orders = null;
    this.deploy = null;
    this.showSetup();
    this.options.onSnapshot?.(this.options.table);
    this.options.onChange?.();
  }

  private refresh(s: Snapshot): void {
    const { elements } = this.options;
    elements.matchBar.hidden = false;
    // End activation and Pass mean nothing until round 1.
    elements.turnBar.hidden = s.phase === 'deploying';
    renderMatchBar(elements.matchBar, s, this.factionNames);
    this.labels.update(s);
    renderEndScreen(elements.endScreen, s, () => this.newMatch());
    this.options.onSnapshot?.(s);
  }

  /** Whether clicks and keys go to deployment now. */
  get deploying(): boolean {
    return this.deploy?.active ?? false;
  }

  /** Clicks, Escape and Enter for the view controller: deployment while it lasts, then the order controls. */
  get routing(): OrderRouting {
    const flow = this;
    return {
      get planning(): boolean {
        return flow.deploying || (flow.orders?.planning ?? false);
      },
      clickModel: (key) => (flow.deploying ? flow.deploy!.clickModel(key) : flow.orders?.clickModel(key)),
      clickSpot: (spot, shift) => (flow.deploying ? flow.deploy!.clickSpot(spot) : flow.orders?.clickSpot(spot, shift)),
      cancel: () => (flow.deploying ? flow.deploy!.cancel() : (flow.orders?.cancel() ?? false)),
      undoSegment: () => (flow.deploying ? false : (flow.orders?.undoSegment() ?? false)),
      confirm: () => (flow.deploying ? flow.deploy!.confirm() : (flow.orders?.confirm() ?? false)),
    };
  }
}
