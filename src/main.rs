#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::process::Command;
use slint::{ComponentHandle, SharedString};

slint::slint! {
    import { Button, LineEdit } from "std-widgets.slint";
    export component MusicWindow inherits Window {
        title: "TODIOX Music";
        width: 380px;
        height: 340px;
        background: rgb(16, 21, 30);
        in-out property <string> status: "Pronto para iniciar o Spotify";
        callback launch();
        callback open_web();
        callback search(string);
        VerticalLayout {
            padding: 22px;
            spacing: 14px;
            Text { text: "◉  TODIOX MUSIC"; color: rgb(30, 215, 96); font-size: 25px; font-weight: 700; }
            Text { text: "Launcher leve para Spotify"; color: rgb(181, 189, 202); font-size: 13px; }
            Rectangle { height: 1px; background: rgb(48, 59, 75); }
            Text { text: root.status; color: rgb(226, 232, 240); wrap: word-wrap; }
            Button { text: "Abrir Spotify instalado"; clicked => { root.launch(); } }
            Button { text: "Abrir Spotify Web"; clicked => { root.open_web(); } }
            Text { text: "Pesquisar uma música ou artista"; color: rgb(181, 189, 202); }
            HorizontalLayout {
                spacing: 8px;
                search_input := LineEdit { placeholder-text: "Digite sua pesquisa"; }
                Button { text: "Buscar"; clicked => { root.search(search_input.text); } }
            }
            Text { text: "Sem navegador embutido. Sem reprodução própria."; color: rgb(120, 134, 154); font-size: 11px; wrap: word-wrap; }
        }
    }
}

fn open_uri(uri: &str) -> Result<(), String> {
    // Only URLs built by this application are passed to the Windows shell.
    let result = Command::new("cmd").args(["/C", "start", "", uri]).spawn();
    result.map(|_| ()).map_err(|e| format!("Não foi possível abrir: {e}"))
}

fn encode_query(query: &str) -> String {
    let mut encoded = String::new();
    for byte in query.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MusicWindow::new()?;
    let weak = ui.as_weak();
    ui.on_launch(move || {
        if let Some(ui) = weak.upgrade() {
            let result = open_uri("spotify:");
            ui.set_status(SharedString::from(match result {
                Ok(()) => "Solicitação enviada ao Spotify instalado".to_string(),
                Err(error) => error,
            }));
        }
    });
    let weak = ui.as_weak();
    ui.on_open_web(move || {
        if let Some(ui) = weak.upgrade() {
            let result = open_uri("https://open.spotify.com/");
            ui.set_status(SharedString::from(match result {
                Ok(()) => "Abrindo Spotify no navegador padrão".to_string(),
                Err(error) => error,
            }));
        }
    });
    let weak = ui.as_weak();
    ui.on_search(move |query| {
        if let Some(ui) = weak.upgrade() {
            let query = query.trim();
            if query.is_empty() {
                ui.set_status("Digite algo para pesquisar".into());
                return;
            }
            let url = format!("https://open.spotify.com/search/{}", encode_query(query));
            let result = open_uri(&url);
            ui.set_status(SharedString::from(match result {
                Ok(()) => format!("Pesquisando: {query}"),
                Err(error) => error,
            }));
        }
    });
    ui.run()
}

#[cfg(test)]
mod tests {
    use super::encode_query;
    #[test]
    fn encodes_spotify_search() {
        assert_eq!(encode_query("rock & roll"), "rock%20%26%20roll");
        assert_eq!(encode_query("música"), "m%C3%BAsica");
    }
}
