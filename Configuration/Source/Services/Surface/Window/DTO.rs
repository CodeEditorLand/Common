//! # Window::DTO: window, tab and editor data transfer objects
//!
//! ## Contract
//!
//! - `Tab::Tab::TabTab::TabInputKind::TabTabInputKind`: tab-input discriminant
//!   with fixed `#[repr(u8)]` values from `UnknownInput = 0` to `MultiDiffInput
//!   = 11`, mirroring `extHost.protocol.js`.
//! - `Tab::Tab::TabTab`, `Tab::Tab::TabTab::TabGroup::TabTabGroup`,
//!   `Tab::Tab::TabTab::TabGroups::TabTabGroups`,
//!   `Editor::TextEditor::EditorTextEditor`,
//!   `State::WindowState::StateWindowState`,
//!   `State::ColorTheme::StateColorTheme` and
//!   `State::ColorThemeKind::StateColorThemeKind`: serializable shapes for the
//!   `window` namespace, fields serialised `camelCase`.
//! - `State::WindowStateSnapshot::StateWindowStateSnapshot`: the persisted
//!   main-window state wire shape (`isFocused`, `isActive`, `isFullScreen`,
//!   `zoomLevel`), distinct from the two-field
//!   `State::WindowState::StateWindowState` returned by
//!   `Window::Provider::GetWindowState`. Missing `IsFocused`/`IsActive` default
//!   to `true`, missing `IsFullScreen` to `false` and missing `ZoomLevel` to
//!   `0.0` (mechanism: serde defaults).
//! - `Session::BrowserTab::SessionBrowserTab`,
//!   `Session::QuickPickSession::SessionQuickPickSession` and
//!   `Session::InputBoxSession::SessionInputBoxSession`: serializable shapes
//!   for the proposed browser-tab surface and the live quick-pick / input-box
//!   controller sessions. `InputBoxSession::SessionInputBoxSession` carries the
//!   additive optional `ValueSelection` (`[start, end]`) and `Busy`
//!   live-controller fields, omitted while `None`.
//! - `Link::LinkPresentationStatus::LinkLinkPresentationStatus`,
//!   `Link::LinkPresentationData::LinkLinkPresentationData`,
//!   `Link::LinkPresentationRule::LinkLinkPresentationRule`,
//!   `Share::ShareProvider::ShareShareProvider`,
//!   `Share::ShareableItem::ShareShareableItem` and
//!   `Share::ProfileContentHandler::ShareProfileContentHandler`: the proposed
//!   link-presentation, share-provider and profile-content-handler shapes.
//! - `MUST NOT` renumber `Tab::Tab::TabTab::TabInputKind::TabTabInputKind` or
//!   `State::ColorThemeKind::StateColorThemeKind`: Cocoon reads the
//!   discriminants as a wire contract (mechanism: `#[repr(u8)]` and fixed
//!   assignments).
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
