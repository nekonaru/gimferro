//! Packs planned downloads into drive limits.
//!
//! Best-fit decreasing: the biggest games are placed first into the drive with
//! the least remaining space that still fits them. A drive is never packed
//! above its limit; exactly at the limit is allowed.

#[derive(Debug, Clone, PartialEq)]
pub struct PackingBin {
    pub storage_id: i64,
    pub limit_gb: f64,
    pub used_gb: f64,
    pub game_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PackingPlan {
    pub bins: Vec<PackingBin>,
    pub unplaced: Vec<i64>,
}

/// `games` are `(game_id, size_gb)`, `bins` are `(storage_id, limit_gb, used_gb)`.
/// The `used_gb` already counts toward the limit and is never exceeded.
pub fn pack_games(games: &[(i64, f64)], bins: &[(i64, f64, f64)]) -> PackingPlan {
    let mut ordered: Vec<(i64, f64)> = games
        .iter()
        .copied()
        .filter(|(_, size)| *size > 0.0)
        .collect();
    ordered.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut result: Vec<PackingBin> = bins
        .iter()
        .map(|(storage_id, limit_gb, used_gb)| PackingBin {
            storage_id: *storage_id,
            limit_gb: *limit_gb,
            used_gb: *used_gb,
            game_ids: Vec::new(),
        })
        .collect();

    let mut unplaced = Vec::new();
    for (game_id, size) in ordered {
        let mut best: Option<usize> = None;
        for (index, bin) in result.iter().enumerate() {
            if bin.used_gb + size <= bin.limit_gb + 1e-9 {
                let remaining = bin.limit_gb - bin.used_gb;
                let best_remaining = best
                    .map(|best| result[best].limit_gb - result[best].used_gb)
                    .unwrap_or(f64::INFINITY);
                if remaining < best_remaining {
                    best = Some(index);
                }
            }
        }

        match best {
            Some(index) => {
                result[index].used_gb += size;
                result[index].game_ids.push(game_id);
            }
            None => unplaced.push(game_id),
        }
    }

    PackingPlan {
        bins: result,
        unplaced,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biggest_games_are_packed_first() {
        let plan = pack_games(&[(1, 300.0), (2, 500.0), (3, 400.0)], &[(10, 900.0, 0.0)]);
        assert_eq!(plan.bins[0].game_ids, vec![2, 3]);
        assert_eq!(plan.unplaced, vec![1]);
    }

    #[test]
    fn exactly_at_the_limit_is_allowed() {
        let plan = pack_games(&[(1, 500.0), (2, 400.0)], &[(10, 900.0, 0.0)]);
        assert!(plan.unplaced.is_empty());
        assert_eq!(plan.bins[0].used_gb, 900.0);
    }

    #[test]
    fn respects_the_already_used_space() {
        let plan = pack_games(&[(1, 300.0)], &[(10, 900.0, 700.0)]);
        assert_eq!(plan.unplaced, vec![1], "300 does not fit in the last 200");
        assert_eq!(plan.bins[0].used_gb, 700.0);

        let plan = pack_games(&[(1, 200.0)], &[(10, 900.0, 700.0)]);
        assert!(plan.unplaced.is_empty());
        assert_eq!(plan.bins[0].used_gb, 900.0);
    }

    #[test]
    fn picks_the_tightest_drive() {
        let plan = pack_games(
            &[(1, 100.0)],
            &[(10, 900.0, 0.0), (11, 900.0, 750.0), (12, 200.0, 0.0)],
        );
        assert_eq!(
            plan.bins[1].game_ids,
            vec![1],
            "tightest fitting drive wins"
        );
    }

    #[test]
    fn zero_sized_games_are_ignored() {
        let plan = pack_games(&[(1, 0.0), (2, 10.0)], &[(10, 100.0, 0.0)]);
        assert_eq!(plan.bins[0].game_ids, vec![2]);
        assert!(plan.unplaced.is_empty());
    }

    #[test]
    fn no_bins_means_everything_is_unplaced() {
        let plan = pack_games(&[(1, 10.0), (2, 5.0)], &[]);
        assert_eq!(plan.unplaced, vec![1, 2]);
    }
}
