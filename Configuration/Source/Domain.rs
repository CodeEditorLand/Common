//! # Library::Domain: domain policy owners: agent, probe, profile, environment descriptor, init data defaults, route, route shell, wind bridge schema, lifecycle and Tauri config

/// The agent and prompt paths VS Code probes (one table, switchable rows).
pub mod Agent;

/// The optional-probe and third-party tool-state decisions.
pub mod Probe;

/// The user-data profile layout VS Code expects.
pub mod Profile;

/// The typed host environment descriptor schema and its TypeScript projection.
pub mod EnvironmentDescriptor;

/// The authored build-route presets, profiles and overlays shared by Mountain,
/// Vine, Water and Maintain.
pub mod Route;

/// The Sky shell variants mapped onto Wind's route catalog.
pub mod RouteShell;

/// VS Code's lifecycle phases reflected from its `LifecyclePhase` enum.
pub mod LifecyclePhase;

/// The config entries reflected from Mountain's Tauri configuration.
pub mod TauriConfig;

/// The typed runtime availability vocabulary and pure resolvers shared by the
/// generated FeatureCore manifest and Mountain's runtime diagnostics.
pub mod FeatureAvailability;

/// The typed extension-host InitData defaults shared by Mountain's builder and
/// Cocoon's generated TypeScript projection.
pub mod InitData;

/// The platform code-signature verifier for update packages on each host.
pub mod PlatformSignature;

/// The detached Ed25519 verifier for update packages and manifests.
pub mod UpdateSignature;

/// The Wind bridge tile and redirect schema rows projected into Wind's
/// generated registries.
pub mod WindBridge;
