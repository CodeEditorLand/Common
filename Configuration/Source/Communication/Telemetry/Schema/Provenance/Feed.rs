//! # Telemetry::Schema::Provenance::Feed: FNV-1a feed helper with a row separator

pub(super) fn Fn(Hash: &mut u64, Text: &str) {
	for Byte in Text.as_bytes() {
		*Hash ^= *Byte as u64;

		*Hash = Hash.wrapping_mul(0x100000001B3);
	}

	*Hash ^= 0x1F;

	*Hash = Hash.wrapping_mul(0x100000001B3);
}
