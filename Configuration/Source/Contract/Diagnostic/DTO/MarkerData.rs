//! # Diagnostic::DTO::MarkerData: One diagnostic marker, compatible with VS Code's `IMarkerData`

/// One diagnostic marker, compatible with VS Code's `IMarkerData`.
///
/// The one marker implementation for every Element: 1-based start/end
/// positions plus optional source, code, model version, related information,
/// tags and reporting origin. Consumers import this owner directly.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DTOMarkerData {
	/// Severity level of the marker.
	pub Severity: u32,

	/// Human-readable diagnostic message.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Message: String,

	/// Start line number (1-based).
	pub StartLineNumber: u32,

	/// Start column number (1-based).
	pub StartColumn: u32,

	/// End line number (1-based).
	pub EndLineNumber: u32,

	/// End column number (1-based).
	pub EndColumn: u32,

	/// Diagnostic source (e.g. `typescript`, `rustc`).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Source: Option<String>,

	/// Diagnostic code for quick-fix lookup (string or object).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Code: Option<Value>,

	/// Document version the marker is associated with.
	#[serde(
		rename = "modelVersionId",
		alias = "modelVersionID",
		skip_serializing_if = "Option::is_none"
	)]
	pub ModelVersionID: Option<u64>,

	/// Related diagnostic information.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub RelatedInformation: Option<Value>,

	/// Additional marker tags.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tags: Option<Vec<u32>>,

	/// Ext-host id that reported the marker, when one did.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Origin: Option<String>,
}

/// Maximum marker message length in bytes.
const MaxMarkerMessageLength: usize = 10_000;

/// Maximum marker source length in bytes.
const MaxSourceLength: usize = 256;

impl DTOMarkerData {
	/// Creates a marker with validated severity, message length and positions.
	///
	/// # Errors
	///
	/// Returns an error when the severity is 0 or above 8, the message exceeds
	/// 10,000 bytes, the start line is after the end line, or the start column
	/// is after the end column on the same line.
	pub fn New(
		Severity: u32,

		Message: String,

		StartLineNumber: u32,

		StartColumn: u32,

		EndLineNumber: u32,

		EndColumn: u32,
	) -> Result<Self, String> {
		if Severity > 8 || Severity == 0 {
			return Err(
				"Invalid severity value: must be 1, 2, 4, or 8".to_string()
			);
		}

		if Message.len() > MaxMarkerMessageLength {
			return Err(format!(
				"Message exceeds maximum length of {} bytes",
				MaxMarkerMessageLength
			));
		}

		let Marker = Self {
			Code: None,
			EndColumn,
			EndLineNumber,
			Message,
			ModelVersionID: None,
			Origin: None,
			RelatedInformation: None,
			Severity,
			Source: None,
			StartColumn,
			StartLineNumber,
			Tags: None,
		};

		Marker.ValidatePosition()?;

		Ok(Marker)
	}

	/// Validates the marker's start and end positions.
	///
	/// # Errors
	///
	/// Returns an error when the start line is after the end line, or the
	/// start column is after the end column on the same line.
	pub fn ValidatePosition(&self) -> Result<(), String> {
		if self.StartLineNumber > self.EndLineNumber {
			return Err("Start line number cannot be greater than end line \
			            number"
				.to_string());
		}

		if self.StartLineNumber == self.EndLineNumber
			&& self.StartColumn > self.EndColumn
		{
			return Err("Start column cannot be greater than end column on \
			            the same line"
				.to_string());
		}

		Ok(())
	}

	/// Sets the source with length validation.
	///
	/// # Errors
	///
	/// Returns an error when `Source` exceeds 256 bytes.
	pub fn SetSource(&mut self, Source: String) -> Result<(), String> {
		if Source.len() > MaxSourceLength {
			return Err(format!(
				"Source exceeds maximum length of {} bytes",
				MaxSourceLength
			));
		}

		self.Source = Some(Source);

		Ok(())
	}

	/// Gets the severity as a `MarkerSeverity` enum if valid; returns `None`
	/// for any other value.
	pub fn GetSeverity(&self) -> Option<MarkerSeverity> {
		match self.Severity {
			8 => Some(MarkerSeverity::Error),

			4 => Some(MarkerSeverity::Warning),

			2 => Some(MarkerSeverity::Information),

			1 => Some(MarkerSeverity::Hint),

			_ => None,
		}
	}

	/// Creates a simple error marker at a single 1-based position.
	pub fn Error(Message: String, LineNumber: u32, Column: u32) -> Self {
		Self {
			EndColumn: Column,

			EndLineNumber: LineNumber,

			Message,

			Severity: MarkerSeverity::Error as u32,

			StartColumn: Column,

			StartLineNumber: LineNumber,
			..Default::default()
		}
	}

	/// Creates a simple warning marker at a single 1-based position.
	pub fn Warning(Message: String, LineNumber: u32, Column: u32) -> Self {
		Self {
			EndColumn: Column,

			EndLineNumber: LineNumber,

			Message,

			Severity: MarkerSeverity::Warning as u32,

			StartColumn: Column,

			StartLineNumber: LineNumber,
			..Default::default()
		}
	}
}

#[cfg(test)]
#[path = "MarkerData/Test.rs"]
mod Test;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Contract::Diagnostic::DTO::MarkerSeverity::DTOMarkerSeverity as MarkerSeverity;
