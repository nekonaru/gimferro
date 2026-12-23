use crate::enums::GameStatus;
use crate::models::{Game, Storage};

/// Only games that exist or are planned count toward a storage total.
pub fn counts_toward_total(status: GameStatus) -> bool {
    matches!(status, GameStatus::BelumDownload | GameStatus::SudahAda)
}

/// The limit used for remaining space: the explicit limit, else the capacity.
pub fn effective_limit(storage: &Storage) -> Option<f64> {
    storage.batas_gb.or(storage.kapasitas_gb)
}

pub fn counted_total_gb(games: &[Game]) -> f64 {
    games
        .iter()
        .filter(|g| counts_toward_total(g.status))
        .map(|g| g.ukuran_gb)
        .sum()
}

pub fn counted_game_count(games: &[Game]) -> i64 {
    games
        .iter()
        .filter(|g| counts_toward_total(g.status))
        .count() as i64
}

/// Over the limit only when a limit exists and the total is strictly greater.
/// Exactly at the limit is fine.
pub fn is_over_limit(storage: &Storage, total_gb: f64) -> bool {
    storage.batas_gb.is_some_and(|limit| total_gb > limit)
}

pub fn remaining_gb(storage: &Storage, total_gb: f64) -> Option<f64> {
    effective_limit(storage).map(|limit| limit - total_gb)
}

/// Progress toward the effective limit, clamped to 0..=1.
pub fn progress_fraction(storage: &Storage, total_gb: f64) -> Option<f64> {
    let limit = effective_limit(storage)?;
    if limit <= 0.0 {
        return None;
    }
    Some((total_gb / limit).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::StorageType;

    fn storage(batas: Option<f64>, kapasitas: Option<f64>) -> Storage {
        Storage {
            id: 1,
            nama: "HDD 1".into(),
            tipe: StorageType::HddEksternal,
            kapasitas_gb: kapasitas,
            batas_gb: batas,
            urutan: 0,
            grup: None,
            folder_path: None,
        }
    }

    fn game(size: f64, status: GameStatus) -> Game {
        Game::new("Game", size, status)
    }

    #[test]
    fn only_downloaded_and_planned_games_count() {
        let games = vec![
            game(10.0, GameStatus::SudahAda),
            game(5.5, GameStatus::BelumDownload),
            game(99.0, GameStatus::Dikecualikan),
            game(99.0, GameStatus::Dieliminasi),
        ];
        assert_eq!(counted_total_gb(&games), 15.5);
        assert_eq!(counted_game_count(&games), 2);
    }

    #[test]
    fn exactly_at_the_limit_is_not_over() {
        let hdd = storage(Some(900.0), Some(1000.0));
        assert!(!is_over_limit(&hdd, 900.0));
        assert!(is_over_limit(&hdd, 900.01));
    }

    #[test]
    fn limit_falls_back_to_capacity() {
        let ssd = storage(None, Some(500.0));
        assert_eq!(effective_limit(&ssd), Some(500.0));
        assert_eq!(remaining_gb(&ssd, 120.0), Some(380.0));
        assert_eq!(progress_fraction(&ssd, 250.0), Some(0.5));
    }

    #[test]
    fn no_limit_means_no_progress() {
        let virtual_drive = storage(None, None);
        assert_eq!(progress_fraction(&virtual_drive, 10.0), None);
        assert_eq!(remaining_gb(&virtual_drive, 10.0), None);
    }

    #[test]
    fn progress_is_clamped() {
        let hdd = storage(Some(900.0), None);
        assert_eq!(progress_fraction(&hdd, 1800.0), Some(1.0));
    }
}
