//! # Transport::Manifest::Entry::Vocabulary::Wire::IsgRPC: whether this is a gRPC wire

impl super::VocabularyWire {

	/// Whether this is a gRPC wire (`gRPCNative` or `gRPCWeb`).
	pub fn IsgRPC(&self) -> bool {
		matches!(self, Self::gRPCNative | Self::gRPCWeb)
	}
}
