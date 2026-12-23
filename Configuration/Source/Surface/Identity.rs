//! # Surface::Identity: the surface id grammar and validator
//!
//! ## Contract
//!
//! - `Kind`: the six surface families - `VSCodeAPI`, `ExtHostRPC`,
//!   `MainThreadRPC`, `Node`, `VSCode` and `Other`.
//! - `Classify(<Surface>) -> Kind`: selects the family by prefix.
//! - `Check(<Surface>) -> Result<Kind, String>`: validates the grammar
//!   `VSCodeAPI/<namespace>/<member>`, `ExtHostRPC/<Shape>[/$<method>]`,
//!   `MainThreadRPC/<Shape>[/$<method>]`, `Node/<builtin>`,
//!   `VSCode/<module-path>/<Symbol>/<member>` or `Other`.
//! - `Valid(<Surface>) -> bool`: `Check` collapsed to a boolean.
//! - Constructors `VSCodeAPI`, `ExtHostRPC`, `MainThreadRPC`, `Node` and
//!   `VSCode` build the canonical id for each family.
//! - `MUST` accept the shape-level `ExtHostRPC/<Shape>` and
//!   `MainThreadRPC/<Shape>` handler surfaces beside the method-level form.
//! - Refuses an empty id, a malformed known-prefix id and an `Other` id with
//!   whitespace or control characters (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not resolve a shape, method or module path against upstream VS Code;
//!   it validates the shape of the id only.
//! - `Other` is a catch-all and does not prove the id names a real surface.
//!
//! Because: Water, Mountain and Cocoon all key rows by surface id; one grammar
//! keeps the prefix and segment spelling identical.

/// The surface id family selected by the id's prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
	/// A `VSCodeAPI/<namespace>/<member>` surface.
	VSCodeAPI,

	/// An `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>` surface.
	ExtHostRPC,

	/// A `MainThreadRPC/<Shape>` or `MainThreadRPC/<Shape>/$<method>` surface.
	MainThreadRPC,

	/// A `Node/<builtin>` surface.
	Node,

	/// A `VSCode/<module-path>/<Symbol>/<member>` surface.
	VSCode,

	/// Any other non-empty surface id without whitespace or control characters.
	Other,
}

impl Kind {
	/// Stable lowercase label for reports.
	pub fn As_Str(self) -> &'static str {
		match self {
			Kind::VSCodeAPI => "vscode-api",

			Kind::ExtHostRPC => "ext-host-rpc",

			Kind::MainThreadRPC => "main-thread-rpc",

			Kind::Node => "node",

			Kind::VSCode => "vscode",

			Kind::Other => "other",
		}
	}
}

/// Selects the surface family by prefix; `Other` when no known prefix matches.
pub fn Classify(Surface:&str) -> Kind {
	if Surface.starts_with("VSCodeAPI/") {
		Kind::VSCodeAPI
	} else if Surface.starts_with("ExtHostRPC/") {
		Kind::ExtHostRPC
	} else if Surface.starts_with("MainThreadRPC/") {
		Kind::MainThreadRPC
	} else if Surface.starts_with("Node/") {
		Kind::Node
	} else if Surface.starts_with("VSCode/") {
		Kind::VSCode
	} else {
		Kind::Other
	}
}

/// Validates `Surface` against the grammar and returns its family.
pub fn Check(Surface:&str) -> Result<Kind, String> {
	if Surface.is_empty() {
		return Err("surface id is empty".to_string());
	}

	if let Some(Rest) = Surface.strip_prefix("VSCodeAPI/") {
		let Parts:Vec<&str> = Rest.split('/').collect();

		if Parts.len() != 2 || !Identifier(Parts[0]) || !Identifier(Parts[1]) {
			return Err(format!(
				"surface id `{Surface}` is not VSCodeAPI/<namespace>/<member>"
			));
		}

		return Ok(Kind::VSCodeAPI);
	}

	if let Some(Rest) = Surface.strip_prefix("ExtHostRPC/") {
		return Check_RPC(Surface, Rest, Kind::ExtHostRPC);
	}

	if let Some(Rest) = Surface.strip_prefix("MainThreadRPC/") {
		return Check_RPC(Surface, Rest, Kind::MainThreadRPC);
	}

	if let Some(Rest) = Surface.strip_prefix("Node/") {
		if Rest.contains('/') || !Identifier(Rest) {
			return Err(format!(
				"surface id `{Surface}` is not Node/<builtin>"
			));
		}

		return Ok(Kind::Node);
	}

	if let Some(Rest) = Surface.strip_prefix("VSCode/") {
		return Check_VSCode(Surface, Rest);
	}

	if Surface.chars().any(|Each| Each.is_whitespace() || Each.is_control()) {
		return Err(format!(
			"surface id `{Surface}` contains whitespace or control characters"
		));
	}

	Ok(Kind::Other)
}

/// Whether `Surface` passes `Check`.
pub fn Valid(Surface:&str) -> bool { Check(Surface).is_ok() }

/// Builds `VSCodeAPI/<namespace>/<member>`.
pub fn VSCodeAPI(Namespace:&str, Member:&str) -> String {
	format!("VSCodeAPI/{Namespace}/{Member}")
}

/// Builds `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>`.
pub fn ExtHostRPC(Shape:&str, Method:Option<&str>) -> String {
	RPC("ExtHostRPC", Shape, Method)
}

/// Builds `MainThreadRPC/<Shape>` or `MainThreadRPC/<Shape>/$<method>`.
pub fn MainThreadRPC(Shape:&str, Method:Option<&str>) -> String {
	RPC("MainThreadRPC", Shape, Method)
}

/// Builds `Node/<builtin>`.
pub fn Node(Builtin:&str) -> String { format!("Node/{Builtin}") }

/// Builds `VSCode/<module-path>/<Symbol>/<member>`.
pub fn VSCode(Module_Path:&str, Symbol:&str, Member:&str) -> String {
	format!("VSCode/{Module_Path}/{Symbol}/{Member}")
}

/// Validates the shape and optional method segments of an RPC surface.
fn Check_RPC(Surface:&str, Rest:&str, Family:Kind) -> Result<Kind, String> {
	let Parts:Vec<&str> = Rest.split('/').collect();

	match Parts.as_slice() {
		[Shape] if Identifier(*Shape) => Ok(Family),

		[Shape, Method]
			if Identifier(*Shape)
				&& (*Method).strip_prefix('$').is_some_and(Identifier) =>
		{
			Ok(Family)
		},

		_ => {
			Err(format!(
				"surface id `{Surface}` is not <family>/<Shape>[/$<method>]"
			))
		},
	}
}

/// Validates the module-path, symbol and member segments of a `VSCode/` id.
fn Check_VSCode(Surface:&str, Rest:&str) -> Result<Kind, String> {
	let Parts:Vec<&str> = Rest.split('/').collect();

	if Parts.len() < 3 {
		return Err(format!(
			"surface id `{Surface}` is not VSCode/<module-path>/<Symbol>/<member>"
		));
	}

	let Symbol = Parts[Parts.len() - 2];

	let Member = Parts[Parts.len() - 1];

	if !Identifier(Symbol) || !Identifier(Member) {
		return Err(format!(
			"surface id `{Surface}` is not VSCode/<module-path>/<Symbol>/<member>"
		));
	}

	if Parts[..Parts.len() - 2].iter().any(|Part| !Safe_Path_Segment(*Part)) {
		return Err(format!(
			"surface id `{Surface}` is not VSCode/<module-path>/<Symbol>/<member>"
		));
	}

	Ok(Kind::VSCode)
}

/// Whether `Segment` is an ASCII identifier (letter or `_`, then alphanumerics
/// or `_`).
fn Identifier(Segment:&str) -> bool {
	let mut Chars = Segment.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')
				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}

/// Whether `Segment` is a non-empty module-path segment that is neither `.`
/// nor `..` and contains no whitespace or control characters.
fn Safe_Path_Segment(Segment:&str) -> bool {
	!Segment.is_empty()
		&& Segment != "."
		&& Segment != ".."
		&& !Segment
			.chars()
			.any(|Each| Each.is_whitespace() || Each.is_control())
}

/// Builds an RPC family id with an optional `$<method>` segment.
fn RPC(Family:&str, Shape:&str, Method:Option<&str>) -> String {
	match Method {
		Some(Method) => format!("{Family}/{Shape}/${Method}"),

		None => format!("{Family}/{Shape}"),
	}
}
