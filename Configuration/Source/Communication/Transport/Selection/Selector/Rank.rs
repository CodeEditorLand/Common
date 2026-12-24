//! # Transport::Selector::Rank: selection scoring and ranking

/// Selects the best transport based on context and capabilities.
pub mod SelectBest;

/// Calculates a suitability score for a transport given the context.
pub mod CalculateScore;

/// Estimates typical latency for a transport type in milliseconds.
pub mod EstimateLatencyMilliseconds;
