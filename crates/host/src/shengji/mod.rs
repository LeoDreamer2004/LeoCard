mod analysis;
mod automation;
mod commands;
mod lifecycle;
mod missing_suits;
mod settlement;
mod snapshot;
mod state;
mod statistics;
mod support;
#[cfg(test)]
mod tests;
mod timing;

use leocard_shengji::finished_reference_point_magnitude;
pub use state::*;
use statistics::SessionStatistics;
use support::*;
