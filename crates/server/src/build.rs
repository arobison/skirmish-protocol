//! Which build this is, and stamping it into the game page.

/// How many characters of the commit id name a build.
pub const BUILD_ID_LEN: usize = 7;

/// The build id of a binary made without a commit id, such as a local build.
pub const LOCAL_BUILD: &str = "dev";

/// The marker in `web/index.html` that [`stamp_page`] replaces.
pub const BUILD_MARKER: &str = "{{BUILD}}";

/// The build id for a commit id: its first 7 characters, or `dev` when
/// there is no commit id. The deploy script passes the commit id in the
/// `SKIRMISH_BUILD` environment variable at compile time.
pub fn build_id(commit: Option<&str>) -> String {
    match commit.map(str::trim) {
        Some(commit) if !commit.is_empty() => commit.chars().take(BUILD_ID_LEN).collect(),
        _ => LOCAL_BUILD.to_string(),
    }
}

/// The game page with every build marker replaced by `build`.
pub fn stamp_page(html: &str, build: &str) -> String {
    html.replace(BUILD_MARKER, build)
}

/// The build id this binary was compiled with.
pub fn this_build() -> String {
    build_id(option_env!("SKIRMISH_BUILD"))
}
