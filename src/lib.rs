use std::{cell::Cell, rc::Rc};

use nsh_core::desktop::WindowAttributes;
use nsh_core::element::desktop::{displays, window as app_window};

use nsh_core::element::palette::WHITE;
use nsh_core::prelude::*;

#[native_module("virt-screen-dimmer-rs/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    let mut second_attributes = WindowAttributes::default();
    second_attributes.transparent = Some(true);
    second_attributes.backdrop = Some(nsh_core::desktop::Backdrop::None);
    second_attributes.shadow = Some(false);
    second_attributes.level = Some(nsh_core::desktop::WindowLevel::AboveDock);
    second_attributes.pointer_events = Some(nsh_core::desktop::WindowPointerEvents::None);
    second_attributes.taskbar = Some(false);

    let display = displays().into_iter().find(|d| d.primary).unwrap();
    let width = display.bounds.size.width.0;
    let height = display.bounds.size.height.0;

    let opacity: Signal<f32> = signal(0.5);

    let mouse_down = Rc::new(Cell::new(false));
    let start_value = Rc::new(Cell::new(0.0_f32));
    let start_x = Rc::new(Cell::new(0.0_f32));
    let slider_width = Rc::new(Cell::new(0.0_f32));
    let slider_left = Rc::new(Cell::new(0.0_f32));

    let main_content = move || {
        view()
            .m_2()
            .flex_1()
            .window_drag(true)
            .child(
                view()
                    .child(
                        view()
                            .bg(WHITE)
                            .h_full()
                            .w(move || percentage(1.0 - opacity.get())),
                    )
                    .on_layout({
                        let slider_width = slider_width.clone();
                        let slider_left = slider_left.clone();

                        move |bounds: &Bounds<Points>| {
                            slider_width.set(bounds.size.width.as_f32());
                            slider_left.set(bounds.left().as_f32());
                        }
                    })
                    .on_press_down({
                        let start_x = start_x.clone();
                        let start_value = start_value.clone();
                        let mouse_down = mouse_down.clone();
                        move |event: &PressEvent| {
                            start_x.set(event.position.x.as_f32());
                            start_value.set(opacity.get());
                            mouse_down.set(true);
                        }
                    })
                    .outline(px(1.0))
                    .w_full()
                    .h_10()
                    .outline_color(WHITE)
                    .window_drag(false),
            )
            .on_mouse_up({
                let mouse_down = mouse_down.clone();
                move |_event: &MouseEvent| {
                    mouse_down.set(false);
                }
            })
            .on_mouse_leave({
                let mouse_down = mouse_down.clone();
                move |_event: &MouseEvent| {
                    mouse_down.set(false);
                }
            })
            .on_mouse_move({
                let slider_width = slider_width.clone();
                let start_x = start_x.clone();
                let start_value = start_value.clone();
                let mouse_down = mouse_down.clone();
                move |event: &MouseEvent| {
                    let width = slider_width.get();
                    if !mouse_down.get() || width <= 0.0 {
                        return;
                    }
                    let delta = (event.position.x.as_f32() - start_x.get()) / width;
                    opacity.set((start_value.get() - delta).clamp(0.0, 0.9));
                }
            })
    };
    let second_content = move || {
        view()
            .flex_1()
            .bg(rgb(0x000000))
            .opacity(move || opacity.get())
    };

    let overlay = app_window()
        .id("overlay")
        .title("Virt Screen Dimmer Overlay")
        .default_size(size(px(width), px(height)))
        .attributes(second_attributes)
        .on_open_change(|_| nsh_core::element::desktop::quit())
        .content(second_content);

    #[cfg(windows)]
    let overlay = overlay.default_mode(nsh_core::desktop::WindowMode::FullScreen);

    view().children([
        app_window()
            .id("controls")
            .title("Virt Screen Dimmer")
            .default_size(size(px(480.0), px(640.0)))
            .on_open_change(|_| nsh_core::element::desktop::quit())
            .content(main_content),
        overlay,
    ])
}
