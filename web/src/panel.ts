// The HTML panel for the selected model: its unit, its stat line and its
// weapons. It formats snapshot values; it works out none of them.

import type { ModelView, Snapshot, UnitView, WeaponView } from './bridge-types';
import { metersText, modelKey, playerText, targetText } from './format';

function el<K extends keyof HTMLElementTagNameMap>(
  doc: Document,
  tag: K,
  text?: string,
  className?: string,
): HTMLElementTagNameMap[K] {
  const e = doc.createElement(tag);
  if (text !== undefined) e.textContent = text;
  if (className) e.className = className;
  return e;
}

/** The stat line as label and text pairs, in the order shown. */
export function statLine(model: ModelView): [string, string][] {
  return [
    ['Health', `${model.health} of ${model.startingHealth}`],
    ['Move', metersText(model.move)],
    ['Resilience', String(model.resilience)],
    ['Armor', targetText(model.armor)],
    ['Ward', model.ward == null ? 'none' : targetText(model.ward)],
    ['Height', metersText(model.height)],
    ['Base', metersText(model.base)],
  ];
}

const WEAPON_COLUMNS = ['Weapon', 'Kind', 'Attacks', 'Accuracy', 'Power', 'Penetration', 'Damage'];

/** A weapon's row: every value its faction file gives it. */
export function weaponRow(w: WeaponView): string[] {
  return [
    w.name,
    w.kind === 'ranged' ? 'Ranged' : 'Close',
    String(w.attacks),
    targetText(w.accuracy),
    String(w.power),
    String(w.penetration),
    String(w.damage),
  ];
}

function unitSection(doc: Document, unit: UnitView): HTMLElement {
  const section = el(doc, 'section', undefined, 'panel-unit');
  section.append(
    el(doc, 'h2', unit.name, 'panel-unit-name'),
    el(doc, 'p', playerText(unit.owner), `panel-owner owner-${unit.owner}`),
    el(doc, 'p', `${unit.modelsLeft} of ${unit.startingModels} models`, 'panel-models'),
  );
  return section;
}

function statsSection(doc: Document, model: ModelView): HTMLElement {
  const list = el(doc, 'dl', undefined, 'panel-stats');
  for (const [label, text] of statLine(model)) {
    list.append(el(doc, 'dt', label), el(doc, 'dd', text));
  }
  return list;
}

function weaponsSection(doc: Document, model: ModelView): HTMLElement {
  const section = el(doc, 'section', undefined, 'panel-weapons');
  section.append(el(doc, 'h3', 'Weapons'));
  if (model.weapons.length === 0) {
    section.append(el(doc, 'p', 'No weapons', 'panel-no-weapons'));
    return section;
  }
  const table = el(doc, 'table');
  const head = el(doc, 'tr');
  for (const c of WEAPON_COLUMNS) head.append(el(doc, 'th', c));
  table.append(el(doc, 'thead'), el(doc, 'tbody'));
  table.tHead!.append(head);
  for (const w of model.weapons) {
    const row = el(doc, 'tr');
    for (const v of weaponRow(w)) row.append(el(doc, 'td', v));
    table.tBodies[0]!.append(row);
  }
  section.append(table);
  return section;
}

/**
 * Shows the selected model in `panel`, or hides the panel when nothing is
 * selected (or the key is not a model in the snapshot).
 */
export function renderPanel(panel: HTMLElement, snapshot: Snapshot, selected: string | null): void {
  const model = selected == null ? undefined : snapshot.models.find((m) => modelKey(m) === selected);
  const unit = model && snapshot.units.find((u) => u.id === model.unit);
  panel.replaceChildren();
  if (!model || !unit) {
    panel.hidden = true;
    return;
  }
  const doc = panel.ownerDocument;
  panel.append(unitSection(doc, unit), statsSection(doc, model), weaponsSection(doc, model));
  panel.hidden = false;
}
