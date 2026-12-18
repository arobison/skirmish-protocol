//! Scenarios of the `hosted-build` capability (add-hosted-build).

use server::{Route, build_id, reply, route, stamp_page};

/// The real game page, as the Worker reads it from `web/dist` (Vite copies
/// its text through unchanged).
const INDEX_HTML: &str = include_str!("../../../web/index.html");

/// The page the Worker serves for a game built from `commit`.
fn served_page(commit: Option<&str>) -> String {
    stamp_page(INDEX_HTML, &build_id(commit))
}

/// The text a player sees in the page's body: no tags, comments or scripts,
/// with runs of whitespace collapsed to one space.
fn visible_text(html: &str) -> String {
    let body = &html[html.find("<body").expect("the page has a body")..];
    let mut text = String::new();
    let mut rest = body;
    while let Some(start) = rest.find('<') {
        text.push_str(&rest[..start]);
        text.push(' ');
        let tail = &rest[start..];
        let end = if tail.starts_with("<!--") {
            tail.find("-->").map(|i| i + 3)
        } else if tail.starts_with("<script") {
            tail.find("</script>").map(|i| i + "</script>".len())
        } else {
            tail.find('>').map(|i| i + 1)
        };
        rest = &tail[end.expect("tags are closed")..];
    }
    text.push_str(rest);
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The build a version request answers, read back from its JSON.
fn reported_build(answer: &server::Reply) -> String {
    let json: serde_json::Value = serde_json::from_str(&answer.body).expect("JSON");
    json["build"].as_str().expect("a build").to_string()
}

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
fn page_of_a_deployed_build() {
    let page = served_page(Some("1a2b3c4d5e6f"));
    let text = visible_text(&page);
    assert!(text.contains("Skirmish Protocol"), "page text: {text}");
    assert!(text.contains("build 1a2b3c4"), "page text: {text}");
    assert!(page.contains("<title>Skirmish Protocol</title>"));
    assert!(!page.contains("{{BUILD}}"));
}

#[test]
fn page_of_a_local_build() {
    let text = visible_text(&served_page(None));
    assert!(text.contains("build dev"), "page text: {text}");
}

#[test]
fn page_and_server_agree() {
    let commit = Some("9f8e7d6c5b4a");
    let text = visible_text(&served_page(commit));
    let answer = version_reply(commit);
    assert!(text.contains("build 9f8e7d6"), "page text: {text}");
    assert_eq!(reported_build(&answer), "9f8e7d6");
}

#[test]
fn page_paths_go_to_the_stamped_page() {
    assert_eq!(route("/"), Route::Page);
    assert_eq!(route("/index.html"), Route::Page);
    assert_eq!(reply(Route::Page, "1a2b3c4"), None);
}
