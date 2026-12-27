use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

const APP_URL: &str = "https://amazing-crafter-z1zt7.ship.place/";

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("Amazing Crafter")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .expect("failed to create window");

    let webview = WebViewBuilder::new(&window)
        .with_url(APP_URL)
        .with_devtools(cfg!(debug_assertions))
        .with_navigation_handler(|url| {
            // свои домены — открываем внутри приложения,
            // внешние ссылки — в системном браузере
            if url.starts_with(APP_URL) {
                true
            } else {
                let _ = open::that(url);
                false
            }
        })
        .build()?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *control_flow = ControlFlow::Exit,
            _ => {
                let _ = &webview; // держим webview живым до выхода
            }
        }
    });
}
