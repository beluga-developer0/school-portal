#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tao::{event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use wry::WebViewBuilder;

fn main() {
    let url = option_env!("SCHOOL_URL").unwrap_or("https://amazing-crafter-z1zt7.ship.place/);
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Школа Онлайн")
        .with_inner_size(tao::dpi::LogicalSize::new(1200.0, 800.0))
        .build(&event_loop).expect("Не удалось создать окно");
    let webview = WebViewBuilder::new().with_url(url)
        .build(&window).expect("Не удалось открыть портал");
    event_loop.run(move |event, _, control_flow| {
        let _keep_alive = &webview;
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
        }
    });
}
