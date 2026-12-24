//! # Probe::Paths: home-relative roots, segments, tool-state and tool-install tables

/// The home-relative application-support roots.
pub mod Root;

/// The executable-relative bundled extension roots.
pub mod Bundle;

/// The bundled build-output path-segment patterns.
pub mod Segment;

/// The home-relative third-party tool state roots a read or stat may touch.
pub mod ToolState;

/// The tool install-root rows Mountain's NodeResolver probes.
pub mod ToolInstall;
