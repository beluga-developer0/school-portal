#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tao::{event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use wry::WebViewBuilder;
fn main() {
    let url = "https://puddle-street-iozv0.ship.place/";
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new().with_title("Школа Онлайн").build(&event_loop).expect("window");
    let webview = WebViewBuilder::new().with_url(url).build(&window).expect("webview");
    event_loop.run(move |event, _, control_flow| {
        let _keep_alive = &webview;
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event { *control_flow = ControlFlow::Exit; }
    });
}
