//! # Common::URI::Scheme: the one authored URI-scheme, authority/path, handler and origin policy registry
//!
//! ## Contract
//!
//! - `Row::Row`: one scheme row with `Scheme` (exact, prefix pattern or `*`
//!   fallback), `Symbol`, `Family`, `Match`, `Authority`, `Path`, `Owner`,
//!   `Capabilities`, `Origins`, `Navigation`, `Reserved` and `Docs`.
//! - `Table::Rows`: the only authored list of URI schemes, authority/path
//!   rules, handler ownership, capabilities and origin policy; the generated
//!   Rust and TypeScript projections and every migrated consumer derive from it
//!   (mechanism: `Maintain Codegen URISchemeRegistry` and `Find`, `Validate`,
//!   `Capability`, `Origin`, `Webview`).
//! - `Find::Fn(Scheme) -> &'static Row`: lowercased exact match, then prefix
//!   match (`vscode-*`), then the `Custom` fallback row.
//! - `Validate::SchemeSyntax(Value) -> bool`: RFC 3986 scheme grammar used by
//!   every scheme-name validator.
//! - `Validate::AuthorityPath(Row, Authority, Path) -> Result<(), Error>`:
//!   enforces the row's authority and path rule.
//! - `Resolve::Fn(Text, Origin) -> Result<Resolved, Error>`: extracts the
//!   scheme, resolves the row, validates authority/path and reports whether the
//!   named ingress `Origin` may use the scheme.
//! - `Capability::ExternalOpen(Scheme) -> bool`: the editor-route external
//!   scheme predicate behind `vscode.open`, `env.openExternal` and Sky's
//!   `editor/openDocument` route.
//! - `Capability::OpenExternal(Scheme) -> bool`: the single OS-open admission
//!   policy consumed by Vine's `openExternal` handler, Mountain's
//!   `NativeHost::OpenExternal` dispatch and Mountain's `urlHandler:open`:
//!   external-open schemes, product deep links and custom extension/fallback
//!   schemes; internal file, channel and webview schemes are refused.
//! - `Origin::NavigationAllowed(Scheme, Host, CustomProtocols) -> bool`: the
//!   webview navigation policy; `Origin::MayUse(Scheme, Origin) -> bool` is the
//!   ingress-origin policy.
//! - `Webview::IsValidCustomProtocol(Scheme) -> bool`: the custom webview
//!   protocol registration predicate (lowercase, at most 32 characters, not a
//!   reserved webview scheme).
//!
//! ## Limits
//!
//! - Scheme comparison is ASCII-case-insensitive for row lookup; the
//!   `ExternalOpen` editor-route predicate stays case-sensitive to preserve
//!   callers that pass an already-lowercased scheme, while `OpenExternal`
//!   resolves through `Find` and is therefore ASCII-case-insensitive.
//! - A custom scheme's actual file-system or text-content provider remains
//!   runtime state owned by Mountain's provider registries; the registry row
//!   names the owner and the default policy only.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "Scheme/Capability.rs"]
pub mod Capability;

#[path = "Scheme/Error.rs"]
pub mod Error;

#[path = "Scheme/Extract.rs"]
pub mod Extract;

#[path = "Scheme/Find.rs"]
pub mod Find;

#[path = "Scheme/Origin.rs"]
pub mod Origin;

#[path = "Scheme/Resolve.rs"]
pub mod Resolve;

#[path = "Scheme/Row.rs"]
pub mod Row;

#[path = "Scheme/Table.rs"]
pub mod Table;

#[path = "Scheme/Validate.rs"]
pub mod Validate;

#[path = "Scheme/Webview.rs"]
pub mod Webview;
