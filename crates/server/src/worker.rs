//! The Workers fetch handler (ADR 0024), compiled only for wasm32.
//!
//! `deploy/wrangler.toml` sends `/`, `/index.html` and `/api/*` here first;
//! every other path is a static asset from `web/dist`, served by Workers
//! without running this code.

use ::worker::{Context, Env, Request, Response, ResponseBuilder, Result, event};

use crate::build::{stamp_page, this_build};
use crate::routes::{Route, reply, route};

/// The static assets binding in `deploy/wrangler.toml`.
const ASSETS: &str = "ASSETS";

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = req.url()?;
    let build = this_build();
    let route = route(url.path());
    if let Some(answer) = reply(route, &build) {
        return Ok(ResponseBuilder::new()
            .with_status(answer.status)
            .with_header("Content-Type", "application/json")?
            .with_header("Cache-Control", "no-cache")?
            .fixed(answer.body.into_bytes()));
    }
    debug_assert_eq!(route, Route::Page);
    page(url, &env, &build).await
}

/// The game page from the static assets, stamped with `build`.
async fn page(mut url: ::worker::Url, env: &Env, build: &str) -> Result<Response> {
    // Ask for `/`: the assets answer `/index.html` with a redirect to `/`.
    url.set_path("/");
    url.set_query(None);
    let mut asset = env.assets(ASSETS)?.fetch(url.to_string(), None).await?;
    if asset.status_code() != 200 {
        return Ok(asset);
    }
    let html = asset.text().await?;
    ResponseBuilder::new()
        .with_header("Cache-Control", "no-cache")?
        .from_html(stamp_page(&html, build))
}
