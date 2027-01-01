//! # Common::Test::IPCVocabulary::Aliases: constants whose Rust name differs from the channel variant spelling
//!
//! Constants whose Rust name differs from the channel variant spelling while
//! naming the same channel wire.

pub(crate) const Const: &[(&str, &str)] = &[(
	"Extensions_Reset_Pinned_State_For_All_User_Extensions",

	"ExtensionsResetPinnedState",
)];
