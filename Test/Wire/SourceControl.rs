//! # Common::Test::Wire::SourceControl: source-control DTO wire shapes
//!
//! ## Contract
//!
//! - `Provider_RootUri_Alias_Round_Trips`: provider metadata serializes
//!   `rootUri`, omits absent options and accepts `rootURI`.
//! - `Create_RootUri_Helper_Alias_Round_Trips`: create metadata serializes `id`
//!   and `rootUri` through `URLSerializationHelper`, omits `handle` when `None`
//!   and accepts `iD`/`rootURI`.
//! - `GroupUpdate_GroupId_Alias_Round_Trips`: group updates serialize `groupId`
//!   and accept `groupID`.
//! - `Resource_ResourceUri_Alias_Round_Trips`: resources serialize
//!   `resourceUri` and accept `resourceURI`.
//! - `QuickDiffState_Uri_Fields_Use_CamelCase`: quick-diff state serializes
//!   `modifiedUri`/`originalUri` and accepts `modifiedURI`/`originalURI`.
//! - `InputBox_Defaults_Visible_False_And_Enabled_True`: the commit box
//!   defaults `visible` to `false` and `enabled` to `true`.

#[path = "SourceControl/Provider_RootUri_Alias_Round_Trips.rs"]
pub mod Provider_RootUri_Alias_Round_Trips;

#[path = "SourceControl/Create_RootUri_Helper_Alias_Round_Trips.rs"]
pub mod Create_RootUri_Helper_Alias_Round_Trips;

#[path = "SourceControl/GroupUpdate_GroupId_Alias_Round_Trips.rs"]
pub mod GroupUpdate_GroupId_Alias_Round_Trips;

#[path = "SourceControl/Resource_ResourceUri_Alias_Round_Trips.rs"]
pub mod Resource_ResourceUri_Alias_Round_Trips;

#[path = "SourceControl/QuickDiffState_Uri_Fields_Use_CamelCase.rs"]
pub mod QuickDiffState_Uri_Fields_Use_CamelCase;

#[path = "SourceControl/InputBox_Defaults_Visible_False_And_Enabled_True.rs"]
pub mod InputBox_Defaults_Visible_False_And_Enabled_True;
