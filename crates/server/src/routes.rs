//! Which request paths the Worker answers itself, and what it answers.

/// What a request path is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `/api/version`: the build this server was made from.
    Version,
    /// `/` or `/index.html`: the game page, stamped with the build.
    Page,
    /// Anything else that reaches the Worker, including every other `/api/` path.
    NotFound,
}

/// The route for a request path (without its query string).
pub fn route(path: &str) -> Route {
    match path {
        "/api/version" => Route::Version,
        "/" | "/index.html" => Route::Page,
        _ => Route::NotFound,
    }
}

/// A JSON answer the Worker builds without the static assets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The HTTP status code.
    pub status: u16,
    /// The JSON body.
    pub body: String,
}

/// The answer to `route` for a server running `build`, or `None` for the
/// page, which the Worker reads from the static assets and stamps.
pub fn reply(route: Route, build: &str) -> Option<Reply> {
    match route {
        Route::Version => Some(Reply {
            status: 200,
            body: serde_json::json!({ "build": build }).to_string(),
        }),
        Route::NotFound => Some(Reply {
            status: 404,
            body: serde_json::json!({ "error": "not found" }).to_string(),
        }),
        Route::Page => None,
    }
}
