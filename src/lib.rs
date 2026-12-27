//! Deterministic packing of sequence indices by token length.

mod balance;
mod packing;
mod segment_tree;

pub use balance::pack;
pub use packing::{Algorithm, Bins, bin_count, pack_with};

mod first_fit;
mod policy;
pub use first_fit::FirstFit;
pub use policy::PackingPolicy;
mod first_fit_decreasing;
pub use first_fit_decreasing::FirstFitDecreasing;
mod best_fit_decreasing;
pub use best_fit_decreasing::BestFitDecreasing;
