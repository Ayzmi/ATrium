// ATrium Browser
// Ringan dan modern: dibangun di atas WebView2 (Windows) / WebKit (Mac) dengan
// tao dan wry. Prototype versi 0.1.0: satu jendela, navigasi via address bar.

use std::cell::RefCell;
use std::rc::Rc;

use tao::dpi::LogicalSize;
use tao::event::{ElementState, Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::keyboard::Key;
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

const DEFAULT_URL: &str = "https://example.com";
const APP_TITLE: &str = "ATrium Browser";

fn main() {
    let event_loop = EventLoopBuilder::new().build();
    let window = WindowBuilder::new()
        .with_title(APP_TITLE)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .build(&event_loop)
        .expect("gagal membuat window browser");

    // WebView2 di Windows / WebKit di Mac yang menangani rendering halaman web.
    let webview = WebViewBuilder::new()
        .with_url(DEFAULT_URL)
        .build(&window)
        .expect("gagal membuat webview browser");

    let url_buffer: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let address_mode = Rc::new(RefCell::new(false));
    let ctrl_held = Rc::new(RefCell::new(false));
    let alt_held = Rc::new(RefCell::new(false));

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
            return;
        }

        if let Event::WindowEvent {
            event:
                WindowEvent::KeyboardInput {
                    device_id: _,
                    event: key_event,
                    is_synthetic: _,
                    ..
                },
            ..
        } = event
        {
            if key_event.state == ElementState::Pressed {
                match &key_event.logical_key {
                    Key::Control => *ctrl_held.borrow_mut() = true,
                    Key::Alt => *alt_held.borrow_mut() = true,
                    _ => {}
                }

                let ctrl = *ctrl_held.borrow();
                let alt = *alt_held.borrow();
                let mut mode = address_mode.borrow_mut();

                // Toggle address bar: Ctrl+L atau Alt+D
                let typed = match &key_event.logical_key {
                    Key::Character(c) => Some(*c),
                    _ => None,
                };
                if let Some(c) = typed {
                    if (ctrl && c == "l") || (alt && c == "d") {
                        *mode = !*mode;
                        url_buffer.borrow_mut().clear();
                        return;
                    }
                }

                if *mode {
                    if key_event.logical_key == Key::Escape {
                        *mode = false;
                    } else if key_event.logical_key == Key::Enter {
                        let url = url_buffer.borrow_mut().clone();
                        if !url.trim().is_empty() {
                            let _ = webview.load_url(&url);
                        }
                        url_buffer.borrow_mut().clear();
                        *mode = false;
                    } else if key_event.logical_key == Key::Backspace {
                        url_buffer.borrow_mut().pop();
                    } else if let Some(text) = &key_event.text {
                        if !text.chars().any(|c| c.is_control()) {
                            url_buffer.borrow_mut().push_str(text);
                        }
                    }
                }
            } else if matches!(key_event.logical_key, Key::Control | Key::Alt) {
                *ctrl_held.borrow_mut() = false;
                *alt_held.borrow_mut() = false;
            }
        }
    });
}
