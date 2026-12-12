//! FDA's quarterly safety signals without the fetch layer: only the quarterly table conversion.
mod record;
mod table;
pub use record::to_signals;
