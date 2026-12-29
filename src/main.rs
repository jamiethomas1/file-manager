// Don't open a console window alongside the app in Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui::{
    App, Bounds, Context, QuitMode, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

const APP_NAME: &str = "File Manager";

struct FileManager;

impl Render for FileManager {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .text_xl()
            .child(APP_NAME)
    }
}

fn main() {
    gpui_platform::application()
        // There is no menu to reopen a window from yet, so quit with the last one on macOS too.
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1000.), px(700.)), cx);
            let window = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some(APP_NAME.into()),
                        ..Default::default()
                    }),
                    app_id: Some("file-manager".into()),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| FileManager),
            );

            // Without a window the process would linger invisibly, so fail loudly instead.
            cx.spawn(async move |_| {
                if let Err(error) = window.await {
                    eprintln!("failed to open window: {error:#}");
                    std::process::exit(1);
                }
            })
            .detach();
            cx.activate(true);
        });
}
