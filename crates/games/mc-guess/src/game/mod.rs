mod guess;
mod match_state;
mod rating;
mod scoring;
mod single;
mod state;
#[cfg(test)]
mod tests;
mod types;

pub use guess::{McGuessRecord, McGuessResult};
pub use match_state::{McGuessMatchLength, McGuessMatchProgress, McGuessMatchState};
pub use rating::reference_point_deltas;
pub use scoring::McGuessScoreGain;
pub use state::McGuessGameState;
pub use types::{McGuessGameError, McGuessRoundView};
