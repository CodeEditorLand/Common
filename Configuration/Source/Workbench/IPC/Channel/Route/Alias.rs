//! # IPC::Channel::Route::Alias: channel ids whose Mountain wire prefix differs from the channel id

/// Channel ids whose Mountain wire prefix differs from the channel id.
pub const Const:&[(&str, &str)] = &[
	("localFilesystem", "file"),

	("localFileSystem", "file"),

	("localGit", "git"),

	("extensionManagement", "extensions"),

	("extensionGallery", "extensions"),

	("browserViewGroup", "browserView"),

	("watcher", "file"),

	("webContentExtractor", "sharedWebContentExtractor"),
];
