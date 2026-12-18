//! # Build: bundler-facing build metadata shared across Elements
//!
//! ## What this is
//!
//! `Define` is the build-time define vocabulary (the esbuild/Vite `define`
//! table) that Wind, Sky and Cocoon all substitute. It lives here so the
//! bundlers cannot drift: `Maintain Codegen Sync` mirrors it to
//! `Element/Wind/Source/Configuration/Defines.ts` with the resolver the
//! bundlers call.
//!
//! ## What it refuses
//!
//! - A define kind outside `Dev` / `Build` / `Env`: the resolver derives only
//!   those three.

pub mod Define;
