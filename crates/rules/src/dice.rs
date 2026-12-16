//! Six-sided dice drawn from a seed (spec: `dice`).
//!
//! Every rule that rolls receives a [`Dice`] source as an argument. There is
//! no global random state.

/// A source of six-sided die results.
pub trait Dice {
    /// Rolls one six-sided die, returning a whole number from 1 to 6.
    fn roll_d6(&mut self) -> u8;
}

/// One die result, keeping the natural value alongside the modified one.
///
/// Rules about natural 1s and 6s read [`Roll::natural`] even after a
/// modifier has been applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Roll {
    natural: u8,
    modifier: i8,
}

impl Roll {
    /// A roll showing `natural`, with no modifier.
    ///
    /// # Panics
    ///
    /// Panics if `natural` is not from 1 to 6.
    pub fn new(natural: u8) -> Self {
        assert!(
            (1..=6).contains(&natural),
            "a d6 shows 1 to 6, got {natural}"
        );
        Self {
            natural,
            modifier: 0,
        }
    }

    /// The same roll with `modifier` applied. The natural value is unchanged.
    pub fn with_modifier(self, modifier: i8) -> Self {
        Self { modifier, ..self }
    }

    /// The number the die showed before any modifier.
    pub fn natural(self) -> u8 {
        self.natural
    }

    /// The net modifier applied to this roll.
    pub fn modifier(self) -> i8 {
        self.modifier
    }

    /// The natural value plus the modifier.
    pub fn modified(self) -> i8 {
        self.natural as i8 + self.modifier
    }
}

/// A seeded, reproducible dice source: the same seed always gives the same
/// rolls.
///
/// Uses SplitMix64, kept in-house so a dependency upgrade can never change
/// the sequence and break saved replays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeededDice {
    state: u64,
}

impl SeededDice {
    /// Creates a dice source from `seed`.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl Dice for SeededDice {
    fn roll_d6(&mut self) -> u8 {
        // Rejection sampling: discard the top sliver of the range that would
        // otherwise make low faces very slightly more likely than high ones.
        const ZONE: u64 = (u64::MAX / 6) * 6;
        loop {
            let x = self.next_u64();
            if x < ZONE {
                return (x % 6) as u8 + 1;
            }
        }
    }
}

/// A test dice source that returns fixed results in order.
///
/// Panics when asked for more rolls than it was given: running out means the
/// test's assumption about the number of rolls is wrong.
#[cfg(test)]
#[derive(Debug, Clone)]
pub(crate) struct ScriptedDice {
    script: Vec<u8>,
    next: usize,
}

#[cfg(test)]
impl ScriptedDice {
    pub(crate) fn new(script: &[u8]) -> Self {
        for &face in script {
            assert!((1..=6).contains(&face), "scripted die {face} is not 1 to 6");
        }
        Self {
            script: script.to_vec(),
            next: 0,
        }
    }

    /// How many dice have been rolled so far.
    pub(crate) fn rolls_made(&self) -> usize {
        self.next
    }
}

#[cfg(test)]
impl Dice for ScriptedDice {
    fn roll_d6(&mut self) -> u8 {
        let Some(&face) = self.script.get(self.next) else {
            panic!(
                "scripted dice ran out: asked for roll {} but the script has only {}",
                self.next + 1,
                self.script.len()
            );
        };
        self.next += 1;
        face
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rolls(dice: &mut impl Dice, n: usize) -> Vec<u8> {
        (0..n).map(|_| dice.roll_d6()).collect()
    }

    #[test]
    fn modified_roll_keeps_its_natural_value() {
        let roll = Roll::new(5).with_modifier(-1);
        assert_eq!(roll.natural(), 5);
        assert_eq!(roll.modified(), 4);
    }

    #[test]
    fn scripted_results_come_back_in_order() {
        let mut dice = ScriptedDice::new(&[3, 1, 6, 6, 2]);
        assert_eq!(rolls(&mut dice, 5), vec![3, 1, 6, 6, 2]);
        assert_eq!(dice.rolls_made(), 5);
    }

    #[test]
    #[should_panic(expected = "scripted dice ran out")]
    fn scripted_dice_panic_when_the_script_runs_out() {
        let mut dice = ScriptedDice::new(&[4]);
        dice.roll_d6();
        dice.roll_d6();
    }

    #[test]
    fn rolls_stay_in_range() {
        let mut dice = SeededDice::new(7);
        for _ in 0..100_000 {
            let face = dice.roll_d6();
            assert!((1..=6).contains(&face), "rolled {face}");
        }
    }

    #[test]
    fn same_seed_same_rolls() {
        let a = rolls(&mut SeededDice::new(1234), 100);
        let b = rolls(&mut SeededDice::new(1234), 100);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_diverge() {
        let a = rolls(&mut SeededDice::new(1), 100);
        let b = rolls(&mut SeededDice::new(2), 100);
        assert_ne!(a, b);
    }

    /// Chi-squared goodness of fit over 60,000 rolls from a fixed seed.
    /// 15.086 is the 1% critical value for 5 degrees of freedom. This only
    /// catches a broken generator; it does not certify randomness quality.
    #[test]
    fn faces_are_fair() {
        const ROLLS: u64 = 60_000;
        const EXPECTED: u64 = ROLLS / 6;
        let mut dice = SeededDice::new(20_261_215);
        let mut counts = [0u64; 6];
        for _ in 0..ROLLS {
            counts[(dice.roll_d6() - 1) as usize] += 1;
        }
        // Statistic times EXPECTED, kept in integers: sum of (observed - expected)^2.
        let scaled: u64 = counts.iter().map(|&c| c.abs_diff(EXPECTED).pow(2)).sum();
        // scaled / EXPECTED <= 15.086  <=>  scaled * 1000 <= 15_086 * EXPECTED
        assert!(
            scaled * 1000 <= 15_086 * EXPECTED,
            "chi-squared {scaled}/{EXPECTED} exceeds 15.086; counts {counts:?}"
        );
    }
}
