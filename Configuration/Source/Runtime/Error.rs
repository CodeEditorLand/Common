//! # Error: the application error namespace
//!
//! ## Contract
//!
//! - Declares `Common` inline, which holds the universal `ErrorCommon` and its
//!   conversions.
//! - `MUST NOT` add a second shared error type: `Error::Common::Enum` is the
//!   crate's shared error type (mechanism: the inline `Common` module is the
//!   only child).
//!
//! ## Limits
//!
//! - Does not split `Common` into a child file: the `Common` module is inline
//!   in this file and owns `ErrorCommon` and its conversions.
//! - Does not preserve underlying error sources: the conversions keep only
//!   their formatted messages (see `Error::Common`).

pub mod Common {
	//! # Error::Common: the universal error enum
	//!
	//! ## Contract
	//!
	//! - `ErrorCommon` is the closed error type for the application:
	//!   filesystem, configuration, command, language-provider, test,
	//!   TreeView/Webview, secret, serialization and catch-all categories, each
	//!   variant carrying its message through `#[error(...)]`.
	//! - `Enum::FromStandardIOError(IOError: std::io::Error, Path: PathBuf,
	//!   OperationContext: &str) -> Self`: maps `NotFound`, `PermissionDenied`
	//!   and `AlreadyExists` to their dedicated filesystem variants and every
	//!   other `ErrorKind` to `FileSystemIO`.
	//! - `From<serde_json::Error>` produces `SerializationError`;
	//!   `From<tauri::Error>` produces `UserInterfaceInteraction`;
	//!   `From<url::ParseError>` and `From<uuid::Error>` produce
	//!   `InvalidArgument`; `From<std::string::FromUtf8Error>` produces
	//!   `SerializationError`.
	//! - `Enum::IsNotImplemented(&self) -> bool` reports whether the value is
	//!   the honest `NotImplemented` refusal, so a caller can branch without
	//!   matching the variant's payload.
	//! - `Enum::NotImplemented { FeatureName }` is the honest refusal for a
	//!   feature this build does not provide; its `Display` names the feature
	//!   and states that the lane-owned Element that owns it must provide the
	//!   behaviour, while Common only reports the refusal (mechanism:
	//!   `#[error(...)]` and the `NotImplementedDisplayNamesFeature` test).
	//!
	//! ## Limits
	//!
	//! - Does not preserve the underlying `std::io::Error`, `serde_json::Error`
	//!   or `tauri::Error`: conversions keep only the formatted message
	//!   (`to_string()`) and do not chain a source.
	//! - Does not classify every `std::io::ErrorKind` individually: only
	//!   `NotFound`, `PermissionDenied` and `AlreadyExists` have dedicated
	//!   variants.
	//! - Does not implement any feature: `NotImplemented` only names the
	//!   missing feature and points at the owning lane-owned Element; that
	//!   Element supplies the behaviour.

	/// A common error enum for the application, encompassing all major
	/// categories of failures that can occur during the execution of effects or
	/// other operations.
	#[derive(Error, Debug, Clone, Serialize, Deserialize)]
	pub enum ErrorCommon {
		// --- FileSystem Errors ---
		/// A filesystem I/O error for a path with a description.
		#[error("FileSystem I/O error for '{Path}': {Description}")]
		FileSystemIO {
			/// The path the operation touched.
			Path: PathBuf,

			/// The failure description.
			Description: String,
		},

		/// A filesystem resource was not found at the path.
		#[error("Resource not found: {0}")]
		FileSystemNotFound(PathBuf),

		/// Permission was denied for a filesystem operation.
		#[error("Permission denied for operation on '{Path}': {Reason}")]
		FileSystemPermissionDenied {
			/// The path whose access was denied.
			Path: PathBuf,

			/// The permission failure description.
			Reason: String,
		},

		/// A filesystem resource already exists at the path.
		#[error("Resource already exists: {0}")]
		FileSystemFileExists(PathBuf),

		/// A path expected to be a directory is not one.
		#[error("Path is not a directory: {0}")]
		FileSystemNotADirectory(PathBuf),

		/// A path expected to be a file is a directory.
		#[error("Path is a directory (expected a file): {0}")]
		FileSystemIsADirectory(PathBuf),

		// --- Configuration Errors ---
		/// A configuration update failed for a key.
		#[error("Configuration update error for key '{Key}': {Description}")]
		ConfigurationUpdate {
			/// The configuration key that could not be updated.
			Key: String,

			/// The failure description.
			Description: String,
		},

		/// Loading configuration failed.
		#[error("Configuration load error: {Description}")]
		ConfigurationLoad {
			/// The failure description.
			Description: String,
		},

		// --- General Application Errors ---
		/// An argument was rejected by name and reason.
		#[error("Invalid argument '{ArgumentName}': {Reason}")]
		InvalidArgument {
			/// The name of the invalid argument.
			ArgumentName: String,

			/// Why the argument was rejected.
			Reason: String,
		},

		/// A requested feature is not implemented by this build.
		#[error(
			"Feature '{FeatureName}' is not implemented by this build; the \
			 lane-owned Element that owns it must provide the behaviour \
			 (Common only reports the refusal)"
		)]
		NotImplemented {
			/// The feature that is not implemented.
			FeatureName: String,
		},

		/// An internal state lock could not be acquired, for example because it
		/// was poisoned.
		#[error("Internal state access error (e.g., lock poisoned): {Context}")]
		StateLockPoisoned {
			/// What state access failed.
			Context: String,
		},

		/// Inter-process communication failed.
		#[error("Inter-process communication error: {Description}")]
		IPCError {
			/// The failure description.
			Description: String,
		},

		/// Access was denied.
		#[error("Access denied: {Reason}")]
		AccessDenied {
			/// Why access was denied.
			Reason: String,
		},

		// --- Command System Errors ---
		/// A command failed during execution.
		#[error("Command '{CommandIdentifier}' execution failed: {Reason}")]
		CommandExecution {
			/// The identifier of the command that failed.
			CommandIdentifier: String,

			/// Why execution failed.
			Reason: String,
		},

		/// A command was not found.
		#[error("Command '{Identifier}' not found")]
		CommandNotFound {
			/// The identifier of the missing command.
			Identifier: String,
		},

		/// A feature is not available in this environment.
		#[error("Feature '{FeatureName}' is not available")]
		FeatureNotAvailable {
			/// The feature that is unavailable.
			FeatureName: String,
		},

		// --- Language Feature Provider Errors ---
		/// A language provider failed to register.
		#[error(
			"Language provider registration failed for '{ProviderType}': \
			 {Reason}"
		)]
		ProviderRegistration {
			/// The provider type that failed to register.
			ProviderType: String,

			/// Why registration failed.
			Reason: String,
		},

		/// A language provider failed during invocation.
		#[error(
			"Language provider '{ProviderIdentifier}' invocation failed: \
			 {Reason}"
		)]
		ProviderInvocation {
			/// The identifier of the provider that failed.
			ProviderIdentifier: String,

			/// Why invocation failed.
			Reason: String,
		},

		// --- Test Framework Errors ---
		/// A test run was not found.
		#[error("Test run '{RunIdentifier}' not found")]
		TestRunNotFound {
			/// The identifier of the missing test run.
			RunIdentifier: String,
		},

		/// A test controller was not found.
		#[error("Test controller '{ControllerIdentifier}' not found")]
		TestControllerNotFound {
			/// The identifier of the missing test controller.
			ControllerIdentifier: String,
		},

		// --- TreeView and Webview Errors ---
		/// A TreeView provider was not found for a view ID.
		#[error("TreeView provider not found for view ID '{ViewIdentifier}'")]
		TreeViewProviderNotFound {
			/// The identifier of the view whose provider is missing.
			ViewIdentifier: String,
		},

		/// A webview was not found by handle.
		#[error("Webview '{Handle}' not found")]
		WebviewNotFound {
			/// The handle of the missing webview.
			Handle: String,
		},

		// --- Other Specific Errors ---
		/// An external service failed.
		#[error("External service '{ServiceName}' failed: {Description}")]
		ExternalServiceError {
			/// The name of the external service.
			ServiceName: String,

			/// The failure description.
			Description: String,
		},

		/// Access to a secret failed.
		#[error("Secret access for key '{Key}' failed: {Reason}")]
		SecretsAccess {
			/// The secret key whose access failed.
			Key: String,

			/// Why access failed.
			Reason: String,
		},

		/// A user-interface interaction failed.
		#[error("UserInterface interaction failed: {Reason}")]
		UserInterfaceInteraction {
			/// Why the interaction failed.
			Reason: String,
		},

		/// Serialization or deserialization failed.
		#[error("Serialization or Deserialization error: {Description}")]
		SerializationError {
			/// The failure description.
			Description: String,
		},

		// --- Catch-all Unknown Error ---
		/// An unknown internal error occurred.
		#[error("An unknown internal error occurred: {Description}")]
		Unknown {
			/// The failure description.
			Description: String,
		},
	}

	pub use ErrorCommon as Enum;

	impl ErrorCommon {
		/// Creates an `ErrorCommon` from a standard `std::io::Error`, mapping
		/// common I/O error kinds to the specific filesystem variants.
		///
		/// `OperationContext` appears only in the fallback `FileSystemIO`
		/// description; the `NotFound`, `PermissionDenied` and `AlreadyExists`
		/// mappings ignore it.
		pub fn FromStandardIOError(
			IOError: std::io::Error,

			Path: PathBuf,

			OperationContext: &str,
		) -> Self {
			let Description = IOError.to_string();

			match IOError.kind() {
				std::io::ErrorKind::NotFound => {
					ErrorCommon::FileSystemNotFound(Path)
				},

				std::io::ErrorKind::PermissionDenied => {
					ErrorCommon::FileSystemPermissionDenied {
						Path,
						Reason: Description,
					}
				},

				std::io::ErrorKind::AlreadyExists => {
					ErrorCommon::FileSystemFileExists(Path)
				},

				_ => {
					ErrorCommon::FileSystemIO {
						Description: format!(
							"Operation '{}' failed: {}",
							OperationContext, Description
						),

						Path,
					}
				},
			}
		}

		/// Reports whether this error is the honest `NotImplemented` refusal.
		pub fn IsNotImplemented(&self) -> bool {
			matches!(self, ErrorCommon::NotImplemented { .. })
		}
	}

	/// Converts one typed file-operation error from `Hosted::File::Port` into
	/// the application error enum while preserving the stable taxonomy code.
	impl From<Hosted::File::Port::Error::PortErrorEnum> for ErrorCommon {
		fn from(Error: Hosted::File::Port::Error::PortErrorEnum) -> Self {
			use Hosted::File::Port::Error::PortErrorEnum as Port_Error;

			match Error {
				Port_Error::Not_Found(Path) => {
					ErrorCommon::FileSystemNotFound(Path)
				},

				Port_Error::Permission_Denied { Path, Reason } => {
					ErrorCommon::FileSystemPermissionDenied { Path, Reason }
				},

				Port_Error::Already_Exists(Path) => {
					ErrorCommon::FileSystemFileExists(Path)
				},

				Port_Error::Not_A_Directory(Path) => {
					ErrorCommon::FileSystemNotADirectory(Path)
				},

				Port_Error::Is_A_Directory(Path) => {
					ErrorCommon::FileSystemIsADirectory(Path)
				},

				Port_Error::IO { Path, Description } => {
					ErrorCommon::FileSystemIO { Path, Description }
				},

				Port_Error::Invalid_Path { Path, Reason } => {
					ErrorCommon::InvalidArgument {
						ArgumentName: "Path".to_string(),

						Reason: format!(
							"Invalid path '{}': {}",
							Path.display(),
							Reason
						),
					}
				},

				Port_Error::Not_Supported { Operation, Reason } => {
					ErrorCommon::FeatureNotAvailable {
						FeatureName: format!(
							"{}: {}",
							Operation.As_Str(),
							Reason
						),
					}
				},

				Port_Error::Remote { Operation, Description } => {
					ErrorCommon::IPCError {
						Description: format!(
							"Remote operation '{}' failed: {}",
							Operation.As_Str(),
							Description
						),
					}
				},

				Port_Error::Unexpected_Response { Operation, Expected } => {
					ErrorCommon::Unknown {
						Description: format!(
							"Operation '{}' returned an unexpected response; \
						 expected {}",
							Operation.As_Str(),
							Expected
						),
					}
				},
			}
		}
	}

	/// Converts a `serde_json::Error` into an `Enum::SerializationError`.
	impl From<serde_json::Error> for ErrorCommon {
		fn from(SerdeError: serde_json::Error) -> Self {
			ErrorCommon::SerializationError {
				Description: SerdeError.to_string(),
			}
		}
	}

	/// Converts a `tauri::Error` into `Enum::UserInterfaceInteraction`.
	impl From<tauri::Error> for ErrorCommon {
		fn from(TauriError: tauri::Error) -> Self {
			ErrorCommon::UserInterfaceInteraction {
				Reason: TauriError.to_string(),
			}
		}
	}

	/// Converts a URL parse failure into `Enum::InvalidArgument`.
	impl From<url::ParseError> for ErrorCommon {
		fn from(ParseError: url::ParseError) -> Self {
			ErrorCommon::InvalidArgument {
				ArgumentName: "URI".to_string(),

				Reason: ParseError.to_string(),
			}
		}
	}

	/// Converts a UUID parse failure into `Enum::InvalidArgument`.
	impl From<uuid::Error> for ErrorCommon {
		fn from(ParseError: uuid::Error) -> Self {
			ErrorCommon::InvalidArgument {
				ArgumentName: "UUID".to_string(),

				Reason: ParseError.to_string(),
			}
		}
	}

	/// Converts invalid UTF-8 text into `Enum::SerializationError`.
	impl From<std::string::FromUtf8Error> for ErrorCommon {
		fn from(UTF8Error: std::string::FromUtf8Error) -> Self {
			ErrorCommon::SerializationError {
				Description: UTF8Error.to_string(),
			}
		}
	}

	/// Proves the honest refusal names the missing feature and the ownership
	/// split between Common and the lane-owned Element.
	#[cfg(test)]
	mod Test {
		#[test]
		fn NotImplementedDisplayNamesFeature() {
			let Message = ErrorCommon::NotImplemented {
				FeatureName: "Example::Feature".to_string(),
			}
			.to_string();

			assert!(Message.contains("Example::Feature"), "{Message}");
			assert!(Message.contains("lane-owned Element"), "{Message}");
			assert!(Message.contains("Common only reports"), "{Message}");
		}

		use super::ErrorCommon;
	}

	use std::path::PathBuf;

	use serde::{Deserialize, Serialize};
	use thiserror::Error;
}
