#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// TODIOX Music: a single embedded WebView2 instance, without the Spotify desktop app.
use std::{path::PathBuf, process::Command};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::ModifiersState,
    window::WindowBuilder,
};
use wry::{WebViewBuilder, WebView};

const HOME: &str = "https://open.spotify.com/";
const MINI_WIDTH: f64 = 430.0;
const MINI_HEIGHT: f64 = 560.0;

fn profile_dir() -> PathBuf {
    let root = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    root.join("TODIOX").join("Music").join("WebView2")
}

fn valid_spotify_url(url: &str) -> bool {
    url == "https://open.spotify.com" ||
    url.starts_with("https://open.spotify.com/") ||
    url.starts_with("https://accounts.spotify.com/")
}

fn open_external(url: &str) {
    // Never pass an untrusted URL through cmd.exe.
    if url.starts_with("https://") || url.starts_with("http://") {
        let _ = Command::new("explorer.exe").arg(url).spawn();
    }
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("TODIOX Music | Spotify Web")
        .with_inner_size(LogicalSize::new(1060.0, 760.0))
        .with_min_inner_size(LogicalSize::new(360.0, 400.0))
        .build(&event_loop)
        .expect("Não foi possível criar a janela do TODIOX Music");

    let data_dir = profile_dir();
    std::fs::create_dir_all(&data_dir).expect("Não foi possível criar o perfil local");
    let webview: WebView = WebViewBuilder::new()
        .with_url(HOME)
        .with_data_directory(data_dir)
        .with_devtools(cfg!(debug_assertions))
        .with_navigation_handler(|url| {
            // Keep Spotify's account sign-in in the same webview.
            // Third-party pages are opened in the default browser.
            if valid_spotify_url(&url) { true } else {
                open_external(&url);
                false
            }
        })
        .build(&window)?;

    let mut mini = false;
    let mut modifiers = ModifiersState::empty();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent { event: WindowEvent::ModifiersChanged(next), .. } => {
                modifiers = next;
            }
            Event::WindowEvent { event: WindowEvent::KeyboardInput { input, .. }, .. } => {
                use tao::event::{ElementState, VirtualKeyCode};
                if input.state == ElementState::Pressed {
                    match input.virtual_keycode {
                        Some(VirtualKeyCode::F11) => {
                            mini = !mini;
                            if mini {
                                window.set_inner_size(LogicalSize::new(MINI_WIDTH, MINI_HEIGHT));
                            } else {
                                window.set_inner_size(LogicalSize::new(1060.0, 760.0));
                            }
                        }
                        Some(VirtualKeyCode::F5) => { let _ = webview.reload(); }
                        Some(VirtualKeyCode::Home) if modifiers.ctrl() => {
                            let _ = webview.load_url(HOME);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::valid_spotify_url;
    #[test]
    fn spotify_navigation_filter() {
        assert!(valid_spotify_url("https://open.spotify.com/"));
        assert!(valid_spotify_url("https://accounts.spotify.com/login"));
        assert!(!valid_spotify_url("https://evil.example/"));
        assert!(!valid_spotify_url("https://open.spotify.com.evil.example/"));
    }
}
