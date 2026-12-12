//! `screenshot`: the PNG is an image reply, however large, and the facts are its text.

use std::path::PathBuf;
use std::sync::Arc;

use amm_client::hub::{HubReply, HubTool};
use headless_input_api::dto::ScreenshotArgs;
use headless_input_api::port::HostResolver;
use headless_input_api::tools::{ScreenshotTool, ToolContext};
use headless_input_core::structs::{ScreenshotLayer, ScreenshotShot};
use serde_json::Value;

use crate::support::{FakePort, FakeSetup};

struct Rig;

impl Rig {
    fn tool(png: Vec<u8>) -> (Arc<FakePort>, ScreenshotTool<FakePort>) {
        let shot = ScreenshotShot {
            png,
            path: PathBuf::from("shots/a.png"),
            width: 3840,
            height: 2160,
            source_width: 3840,
            source_height: 2160,
            layer: ScreenshotLayer::Game,
        };
        let port = Arc::new(FakePort::new(FakeSetup { screenshot: Some(shot), ..FakeSetup::default() }));
        let tool = ScreenshotTool::new(ToolContext::new(Arc::clone(&port), HostResolver::new_shared()));
        (port, tool)
    }

    fn args(layers: Option<&str>) -> ScreenshotArgs {
        ScreenshotArgs { layers: layers.map(str::to_owned), max_width: Some(3840) }
    }
}

#[test]
fn screenshot_over_2mb_is_image_reply() {
    let png: Vec<u8> = (0..3_000_000u32).map(|index| (index % 251) as u8).collect();
    let (_, tool) = Rig::tool(png.clone());

    let reply = tool.call(Rig::args(Some("game"))).unwrap();

    let HubReply::Image { png: sent, text } = reply else { panic!("not an image reply") };
    assert_eq!(sent, png);
    let text: Value = serde_json::from_str(&text.unwrap()).unwrap();
    assert!(text.get("png_base64").is_none(), "{text}");
    assert_eq!(text["path"], "shots/a.png");
    assert_eq!(text["layers"], "game");
    assert_eq!(text["width"], 3840);
}

#[test]
fn a_bad_layer_is_bad_request() {
    let (port, tool) = Rig::tool(vec![1, 2, 3]);

    let error = tool.call(Rig::args(Some("everything"))).unwrap_err();

    assert_eq!(error.status, 400);
    assert!(!port.did("screenshot"));
}

#[test]
fn a_refused_screenshot_is_a_conflict() {
    let port = Arc::new(FakePort::plain());
    let tool = ScreenshotTool::new(ToolContext::new(port, HostResolver::new_shared()));

    let error = tool.call(Rig::args(None)).unwrap_err();

    assert_eq!(error.status, 409);
}
