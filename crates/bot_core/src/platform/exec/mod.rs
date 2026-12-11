// free signals: https://194-242-56-10.sslip.io/m/gh
//! Paper order execution (platform BLUEPRINT ADR-P1, F2-01).
//!
//! [`PaperExecution`] implements [`shared_core::market::Execution`] over the
//! normalized public events of the F1 connectors. It is the only `Execution`
//! in the codebase: no keys, no venue order calls.

mod paper;
#[cfg(test)]
mod queue_tests;
#[cfg(test)]
mod replace_tests;
#[cfg(test)]
mod venue_tests;

pub use paper::{with_touch, FeeBook, ImpactModel, PaperConfig, PaperExecution, QueueModel, ReplaceMode, VenueLatency};
