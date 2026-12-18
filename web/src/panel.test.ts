// @vitest-environment happy-dom
import { describe, expect, test } from 'vitest';
import type { ModelView, Snapshot } from './bridge-types';
import { renderPanel } from './panel';
import { model, snapshot, squad, unit, weapon } from './test-fixtures';

function show(s: Snapshot, key: string) {
  const panel = document.createElement('aside');
  renderPanel(panel, s, key);
  return panel;
}

/** The stat line shown, label to text. */
function stats(panel: HTMLElement): Record<string, string> {
  const labels = [...panel.querySelectorAll('dt')].map((e) => e.textContent!);
  const values = [...panel.querySelectorAll('dd')].map((e) => e.textContent!);
  return Object.fromEntries(labels.map((l, i) => [l, values[i]!]));
}

function one(m: Partial<ModelView>): Snapshot {
  return snapshot({ units: [unit(0, 'Command Team', 'A')], models: [model(0, 0, m)] });
}

describe('unit', () => {
  // Scenario: Squad that lost two models
  test('squad that lost two models', () => {
    const s = squad(0, 'Line Squad', 'B', 5, 300, 2);
    const panel = show(snapshot({ units: [s.unit], models: s.models }), '0:3');
    expect(panel.hidden).toBe(false);
    expect(panel.querySelector('.panel-unit-name')!.textContent).toBe('Line Squad');
    expect(panel.querySelector('.panel-owner')!.textContent).toBe('Player B');
    expect(panel.querySelector('.panel-models')!.textContent).toBe('3 of 5 models');
  });
});

describe('stat line', () => {
  // Scenario: Wounded leader
  test('wounded leader', () => {
    const panel = show(
      one({ health: 2, startingHealth: 3, move: 60, resilience: 4, armor: 3, ward: 5, height: 22, base: 13 }),
      '0:0',
    );
    expect(stats(panel)).toEqual({
      Health: '2 of 3',
      Move: '6 m',
      Resilience: '4',
      Armor: '3+',
      Ward: '5+',
      Height: '2.2 m',
      Base: '1.3 m',
    });
  });

  // Scenario: No Ward
  test('no ward', () => {
    const ward = stats(show(one({ ward: null }), '0:0'))['Ward']!;
    expect(ward).toBe('none');
    expect(ward).not.toMatch(/\d/);
  });
});

describe('weapons', () => {
  // Scenario: Rifle in the panel
  test('rifle in the panel', () => {
    const panel = show(
      one({ weapons: [weapon({ name: 'Rifle', attacks: 2, accuracy: 4, power: 4, penetration: 0, damage: 1 })] }),
      '0:0',
    );
    const head = [...panel.querySelectorAll('th')].map((e) => e.textContent);
    const row = [...panel.querySelectorAll('tbody td')].map((e) => e.textContent);
    expect(head).toEqual(['Weapon', 'Kind', 'Attacks', 'Accuracy', 'Power', 'Penetration', 'Damage']);
    expect(row).toEqual(['Rifle', 'Ranged', '2', '4+', '4', '0', '1']);
  });

  // Scenario: Unarmed model
  test('unarmed model', () => {
    const panel = show(one({ weapons: [] }), '0:0');
    expect(panel.querySelector('.panel-weapons')!.textContent).toContain('No weapons');
    expect(panel.querySelector('table')).toBeNull();
  });
});

test('no selection hides the panel', () => {
  const panel = show(one({}), '0:0');
  renderPanel(panel, one({}), null);
  expect(panel.hidden).toBe(true);
  expect(panel.childElementCount).toBe(0);
});
