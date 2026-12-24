//! # Transport::Manifest::Entry::Vocabulary::Wire::IsGrpc: whether this is a gRPC wire

impl super::Enum {
	/// Whether this is a gRPC wire (`GrpcNative` or `GrpcWeb`).
	pub fn IsGrpc(&self) -> bool {
		matches!(self, Self::GrpcNative | Self::GrpcWeb)
	}
}
