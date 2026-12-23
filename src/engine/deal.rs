use super::{Idea, Pair, Rng};
use std::collections::BTreeMap;

type Pitch = &'static Idea;

// One copy per concept, even when a popular stack has dozens of matches.
pub(super) fn plan(pool: &[Pair], key: u64) -> Vec<Pitch> {
    let mut eligible = BTreeMap::new();
    for &(idea, route) in pool {
        let entry = eligible.entry(&idea.id).or_insert((idea, false));
        entry.1 |= route.legacy();
    }
    let mut rng = Rng(key ^ 0x6465616c);
    let mut left: Vec<_> = eligible.into_values().collect();
    rng.shuffle(&mut left);
    let mut blocks = vec![Vec::new(); left.len().div_ceil(10)];
    for block in &mut blocks {
        if let Some(index) = left.iter().position(|(_, retro)| *retro) {
            block.push(left.swap_remove(index).0);
        }
    }
    for (tone, quota) in [("grounded", 3), ("twisted", 5), ("wild", 2)] {
        for block in &mut blocks {
            for _ in block.iter().filter(|i| i.tone == tone).count()..quota {
                let Some(index) = left.iter().position(|(i, _)| i.tone == tone) else {
                    break;
                };
                block.push(left.swap_remove(index).0);
            }
        }
    }
    // Narrow filters can leave quotas unfilled. Compact the hand before cycling.
    let mut order: Vec<_> = blocks
        .into_iter()
        .flatten()
        .chain(left.into_iter().map(|p| p.0))
        .collect();
    refine(&mut order, &mut rng);
    order
}

fn collisions(block: &[Pitch]) -> usize {
    block
        .iter()
        .enumerate()
        .map(|(n, i)| block[..n].iter().filter(|j| j.family == i.family).count())
        .sum()
}

fn refine(order: &mut [Pitch], rng: &mut Rng) {
    let (blocks, _) = order.as_chunks_mut::<10>();
    if blocks.len() < 2 {
        return;
    }
    for _ in 0..100 {
        let a = rng.pick(blocks.len());
        let b = (a + 1 + rng.pick(blocks.len() - 1)) % blocks.len();
        let (lo, hi) = blocks.split_at_mut(a.max(b));
        let x = &mut lo[a.min(b)];
        let y = &mut hi[0];
        // Keep the first slot reserved for retro and exchange like tones only.
        let i = 1 + rng.pick(9);
        let Some(j) = (1..10).find(|&j| y[j].tone == x[i].tone && y[j].family != x[i].family)
        else {
            continue;
        };
        let before = collisions(x) + collisions(y);
        std::mem::swap(&mut x[i], &mut y[j]);
        if collisions(x) + collisions(y) >= before {
            std::mem::swap(&mut x[i], &mut y[j]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Deck;

    #[test]
    fn candidate_swaps_never_trade_variety_for_repetition() {
        let mut wins = 0;
        for seed in 0..100 {
            let mut order = Deck::new(Default::default(), seed).unwrap().order;
            let mut rng = Rng(seed);
            rng.shuffle(&mut order);
            let score = |cards: &[Pitch]| cards.chunks(10).map(collisions).sum::<usize>();
            let before = score(&order);
            let original = order.clone();
            refine(&mut order, &mut rng);
            assert!(score(&order) <= before);
            wins += usize::from(score(&order) < before);
            for (n, (a, b)) in order.iter().zip(&original).enumerate() {
                assert_eq!(a.tone, b.tone);
                if n % 10 == 0 {
                    assert_eq!(a.id, b.id);
                }
            }
        }
        assert!(wins > 90);
    }
}
