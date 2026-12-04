use std::process::ExitCode;
use laravel::{Application, prelude::*};
use serde_json::json;
mod extraction;

fn main() -> ExitCode {
    Application::configure()
        .with_routing(|routing, _| {
            routing.api(|route: &mut Router| {
                route.get("/version", async || Json(json!({"laravel": laravel::VERSION})));
                route.get("/documents", async || Json(extraction::sample()));
            }).health("/up");
        })
        .run()
}
