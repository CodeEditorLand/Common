//! # Webview DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the Webview and
//! WebviewPanel APIs; it declares the `DTO` namespace and its `ContentOptions`
//! child.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DTO::ContentOptions`
//!   owns the options shape and its refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for webview content options (e.g., allow scripts, local resource roots).
pub mod ContentOptions;
