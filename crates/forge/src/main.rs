//! Minimal gpui shell for an Android-focused IDE.

use gpui::{
    App, Application, Bounds, Context, FontWeight, SharedString, TitlebarOptions, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

struct ForgeRoot {
    tagline: SharedString,
}

impl Render for ForgeRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .bg(rgb(0x1e1e1e))
            .text_color(rgb(0xd4d4d4))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(220.0))
                    .border_r_1()
                    .border_color(rgb(0x3c3c3c))
                    .p_3()
                    .gap_1()
                    .child(nav_item("Explorer"))
                    .child(nav_item("Build"))
                    .child(nav_item("Devices"))
                    .child(nav_item("Logcat")),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .p_8()
                    .gap_3()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .child("Forge"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x858585))
                            .child(self.tagline.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(0x3c3c3c))
                            .bg(rgb(0x252526))
                            .child(
                                div()
                                    .text_color(rgb(0x6a6a6a))
                                    .child("Open a folder to start working on an Android project."),
                            ),
                    ),
            )
    }
}

fn nav_item(label: &'static str) -> gpui::Div {
    div()
        .px_2()
        .py_1()
        .rounded_md()
        .text_sm()
        .hover(|style| style.bg(rgb(0x2a2d2e)))
        .child(label)
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(960.0), px(600.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Forge".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| ForgeRoot {
                    tagline: "An Android development environment — UI shell.".into(),
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
