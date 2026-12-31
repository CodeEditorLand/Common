//! # Template: Common's local lexeme
//!
//! ## Contract
//!
//! - `C!` inherits the shared Factory lexicon and adds three crate-specific
//!   shapes: `Meta_Option(Value, Key)` and `Meta_Text(Value, Key)` extract an
//!   optional parsed value or a cloned string from a string-keyed metadata map,
//!   and `Require_Argument(Value, Name, Reason)` returns the value or
//!   `Error::Common::Enum::InvalidArgument` naming the argument and reason.
//! - Refuses a shape outside the shared Factory lexicon and these three shapes
//!   (mechanism: `L!` shape table); a shape whose fold fails is reported at the
//!   shape's name span.
//!
//! ## Limits
//!
//! - Covers only `BBTreeMap<String, String>` metadata and the `InvalidArgument`
//!   refusal; the shared `Factory::T!` lexicon owns the `serde_json::Value`
//!   extraction shapes.
//!
//! Because: `Transport::Request` reads `timeout_ms` and `priority` from
//! metadata, and `IPC::Proxy` refuses a call without a `Method` string; both
//! shapes are declared once here instead of repeating the parse-or-refuse rule
//! at each call site.

L! {
	local C

	shape Meta_Option(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.parse().ok())
	};

	shape Meta_Text(Value, Key) = quote {
		(#Value).get(#Key).cloned()
	};

	shape Require_Argument(Value, Name, Reason) = quote {
		(#Value).ok_or_else(|| crate::Error::Common::ErrorCommon::InvalidArgument {
			ArgumentName:(#Name).to_string(),
			Reason:(#Reason).to_string(),
		})
	};
}

use Lexeme::L;
