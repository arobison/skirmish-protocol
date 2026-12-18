//! Scenarios of the `hosted-build` capability (add-hosted-build).

use server::{Route, build_id, reply, route};

/// The JSON a version request answers for a server built from `commit`.
fn version_reply(commit: Option<&str>) -> server::Reply {
    reply(route("/api/version"), &build_id(commit)).expect("the Worker answers /api/version")
}

#[test]
fn version_of_a_deployed_build() {
    let answer = version_reply(Some("1a2b3c4d5e6f"));
    assert_eq!(answer.status, 200);
    assert_eq!(answer.body, r#"{"build":"1a2b3c4"}"#);
}

#[test]
fn local_build_with_no_commit() {
    let answer = version_reply(None);
    assert_eq!(answer.status, 200);
    assert_eq!(answer.body, r#"{"build":"dev"}"#);
    // An empty variable counts as no commit id.
    assert_eq!(build_id(Some("")), "dev");
}

#[test]
fn unknown_server_path() {
    assert_eq!(route("/api/nothing-here"), Route::NotFound);
    let answer = reply(route("/api/nothing-here"), "1a2b3c4").expect("the Worker answers it");
    assert_eq!(answer.status, 404);
    assert_eq!(answer.body, r#"{"error":"not found"}"#);
}

#[test]
fn page_paths_go_to_the_stamped_page() {
    assert_eq!(route("/"), Route::Page);
    assert_eq!(route("/index.html"), Route::Page);
    assert_eq!(reply(Route::Page, "1a2b3c4"), None);
}
