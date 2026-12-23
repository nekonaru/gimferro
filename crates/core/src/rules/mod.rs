pub mod capacity;
pub mod name;
pub mod number;
pub mod packing;

pub use capacity::{
    counted_game_count, counted_total_gb, counts_toward_total, effective_limit, is_over_limit,
    progress_fraction, remaining_gb,
};
pub use name::{normalize_name, split_version};
pub use number::parse_gb;
pub use packing::{PackingPlan, pack_games};
