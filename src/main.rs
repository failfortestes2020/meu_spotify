#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// TODIOX Music: a single embedded WebView2 instance, without the Spotify desktop app.
use std::process::Command;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::{WebViewBuilder, WebView};

const HOME: &str = "https://open.spotify.com/";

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

    let webview: WebView = WebViewBuilder::new()
        .with_url(HOME)
        .with_devtools(false)
        .with_initialization_script(r#"
            (() => {
              const style = document.createElement("style");
              style.textContent = `
                *, *::before, *::after {
                  animation-duration: 0.001ms !important;
                  animation-iteration-count: 1 !important;
                  transition-duration: 0.001ms !important;
                  scroll-behavior: auto !important;
                }
              `;
              const install = () => {
                if (!document.getElementById("todiox-reduced-motion")) {
                  style.id = "todiox-reduced-motion";
                  (document.head || document.documentElement).appendChild(style);
                }
              };
              install();
              document.addEventListener("DOMContentLoaded", install, { once: true });
            })();
        "#)
        .with_navigation_handler(|url| {
            // Keep Spotify's account sign-in in the same webview.
            // Third-party pages are opened in the default browser.
            if valid_spotify_url(&url) { true } else {
                open_external(&url);
                false
            }
        })
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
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
