//! # Library::Communication: transport layer and telemetry

// --- Transport Layer ---
/// Transport-agnostic communication abstractions (gRPC, IPC, WASM).
pub mod Transport;

// --- Telemetry ---
/// Shared OTLP emit module. Used by every Rust sidecar (Air, Echo,
/// Rest, Grove, Mist, SideCar). Mountain keeps its own compile-time
/// constants under `Binary/Build/Telemetry/*`.
pub mod Telemetry;
