//! # Transport::Manifest::Entry::Vocabulary::Direction: which way a manifest row flows between client and host

/// Which way a manifest row flows between client and host.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VocabularyDirectionEnum {

	/// Client/renderer to host/Mountain.
	ClientToHost,

	/// Host/Mountain to client/renderer.
	HostToClient,

	/// Either direction on one channel.
	Bidirectional,
}

use serde::{Deserialize, Serialize};
