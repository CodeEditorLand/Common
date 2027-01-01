//! # Surface::Identity::Classify::Valid: whether a surface id passes validation

/// Whether `Surface` passes `Check::Fn`.
pub fn Fn(Surface: &str) -> bool { super::Check::Fn(Surface).is_ok() }
