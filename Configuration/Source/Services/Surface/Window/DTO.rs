//! # Window::DTO: window, tab and editor data transfer objects
//!
//! ## Contract
//!
//! - `Tab::Tab::Struct::TabInputKind::Enum`: tab-input discriminant with fixed
//!   `#[repr(u8)]` values from `UnknownInput = 0` to `MultiDiffInput = 11`,
//!   mirroring `extHost.protocol.js`.
//! - `Tab::Tab::Struct`, `Tab::Tab::Struct::TabGroup::Struct`,
//!   `Tab::Tab::Struct::TabGroups::Struct`, `Editor::TextEditor::Struct`,
//!   `State::WindowState::Struct`, `State::ColorTheme::Struct` and
//!   `State::ColorThemeKind::Enum`: serializable shapes for the `window`
//!   namespace, fields serialised `camelCase`.
//! - `State::WindowStateSnapshot::Struct`: the persisted main-window state wire
//!   shape (`isFocused`, `isActive`, `isFullScreen`, `zoomLevel`), distinct
//!   from the two-field `State::WindowState::Struct` returned by
//!   `Window::Provider::GetWindowState`. Missing `IsFocused`/`IsActive` default
//!   to `true`, missing `IsFullScreen` to `false` and missing `ZoomLevel` to
//!   `0.0` (mechanism: serde defaults).
//! - `Session::BrowserTab::Struct`, `Session::QuickPickSession::Struct` and
//!   `Session::InputBoxSession::Struct`: serializable shapes for the proposed
//!   browser-tab surface and the live quick-pick / input-box controller
//!   sessions. `InputBoxSession::Struct` carries the additive optional
//!   `ValueSelection` (`[start, end]`) and `Busy` live-controller fields,
//!   omitted while `None`.
//! - `Link::LinkPresentationStatus::Struct`,
//!   `Link::LinkPresentationData::Struct`,
//!   `Link::LinkPresentationRule::Struct`, `Share::ShareProvider::Struct`,
//!   `Share::ShareableItem::Struct` and `Share::ProfileContentHandler::Struct`:
//!   the proposed link-presentation, share-provider and profile-content-handler
//!   shapes.
//! - `MUST NOT` renumber `Tab::Tab::Struct::TabInputKind::Enum` or
//!   `State::ColorThemeKind::Enum`: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate `Input` or `Selections` payloads: they stay opaque
//!   `Value`s because each tab/editor input kind has a different shape.
//! - Does not model event subscriptions; events cross `IPC::SkyEvent` and the
//!   extension host proxy.

/// link-presentation DTOs
pub mod Link;

/// share-provider and profile-content-handler DTOs
pub mod Share;

/// window text-editor DTOs
pub mod Editor;

/// browser-tab and quick-pick/input-box session DTOs
pub mod Session;

/// window state, colour-theme and serde default DTOs
pub mod State;

/// window tab and tab-group DTOs
pub mod Tab;
