//! Deterministic packing of sequence indices by token length.

mod balance;
mod packing;

pub use balance::pack;
pub use packing::{Algorithm, Bins, bin_count, pack_with};
