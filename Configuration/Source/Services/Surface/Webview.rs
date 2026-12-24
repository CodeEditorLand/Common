//! # Webview: the webview service contract
//!
//! ## Contract
//!
//! - Declares the `Webview` namespace and its children: `Provider` (the
//!   webview-panel trait) and `DTO` (the content and security options).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Webview::Provider` owns the
//!   webview contract and its refusals.
//!
//! Schema index: `Webview` declares the `Webview` namespace and its children.

/// The webview-panel contract.
pub mod Provider;

/// The content and security options of a webview.
pub mod DTO;
