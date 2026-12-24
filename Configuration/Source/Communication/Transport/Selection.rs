//! # Transport::Selection: transport selector, environment and registry

/// How a transport is chosen from the registered ones.
pub mod Selector;

/// What the host can do, and what a selection requires.
pub mod Environment;

/// The registry of transport implementations.
pub mod Registry;
