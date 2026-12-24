//! # Probe::Benign::tests: tests

use super::Fn::Fn as Fn;


	/// A Windows native path matches the same slash-based table row.
	#[test]
	fn MatchesBackslashSeparatedPaths() {
		assert!(Fn("C:\\Users\\User\\.vscode\\settings.json"));

		assert!(Fn(
			"C:\\Users\\User\\AppData\\Roaming\\Land\\User\\globalStorage\\state.vscdb"
		));

		assert!(!Fn("C:\\Users\\User\\notes.txt"));
	}

	/// POSIX paths and the URI-scheme row keep matching unchanged.
	#[test]
	fn MatchesPosixPaths() {
		assert!(Fn("/home/user/.vscode/settings.json"));

		assert!(Fn("/Applications/Visual Studio Code.app/Contents/Info.plist"));

		assert!(!Fn("/home/user/notes.txt"));
	}
