#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use slint::{ComponentHandle, SharedString};
use std::{process::Command, time::Duration};

slint::slint! {
    #[edition = "1.19"]
    import { Button, LineEdit } from "std-widgets.slint";
    export component MusicWindow inherits Window {
        title: "TODIOX Music";
        width: 410px;
        height: 490px;
        background: rgb(16, 21, 30);
        in-out property <string> status: "Aguardando Spotify...";
        in-out property <string> track: "Nenhuma música detectada";
        in-out property <string> artist: "Inicie a reprodução no Spotify";
        in-out property <string> playback: "Sem reprodução";
        callback launch();
        callback open_web();
        callback search(string);
        callback media_command(string);
        VerticalLayout {
            padding: 22px;
            spacing: 12px;
            Text { text: "◉  TODIOX MUSIC"; color: rgb(30, 215, 96); font-size: 25px; font-weight: 700; }
            Text { text: "Mini player nativo para Windows"; color: rgb(181, 189, 202); font-size: 13px; }
            Rectangle { height: 1px; background: rgb(48, 59, 75); }
            Rectangle {
                height: 115px;
                background: rgb(25, 34, 44);
                border-radius: 12px;
                VerticalLayout {
                    padding: 14px;
                    spacing: 5px;
                    Text { text: "♫"; color: rgb(30, 215, 96); font-size: 27px; }
                    Text { text: root.track; color: white; font-size: 17px; font-weight: 700; overflow: elide; }
                    Text { text: root.artist; color: rgb(181, 189, 202); font-size: 13px; overflow: elide; }
                    Text { text: root.playback; color: rgb(30, 215, 96); font-size: 11px; }
                }
            }
            HorizontalLayout {
                spacing: 8px;
                Button { text: "⏮"; clicked => { root.media_command("previous"); } }
                Button { text: "⏯ Play / Pause"; clicked => { root.media_command("toggle"); } }
                Button { text: "⏭"; clicked => { root.media_command("next"); } }
            }
            Text { text: root.status; color: rgb(181, 189, 202); font-size: 12px; wrap: word-wrap; }
            Button { text: "Abrir Spotify instalado"; clicked => { root.launch(); } }
            Button { text: "Abrir Spotify Web"; clicked => { root.open_web(); } }
            Text { text: "Pesquisar música ou artista"; color: rgb(181, 189, 202); }
            HorizontalLayout {
                spacing: 8px;
                search_input := LineEdit { placeholder-text: "Buscar no Spotify"; }
                Button { text: "Buscar"; clicked => { root.search(search_input.text); } }
            }
            Text { text: "Controle via mídia do Windows • sem WebView"; color: rgb(120, 134, 154); font-size: 11px; }
        }
    }
}

fn open_uri(uri: &str) -> Result<(), String> {
    Command::new("cmd").args(["/C", "start", "", uri])
        .spawn().map(|_| ()).map_err(|e| format!("Falha ao abrir: {e}"))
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

#[cfg(windows)]
mod media {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
    };

    fn spotify_session() -> Result<GlobalSystemMediaTransportControlsSession, String> {
        let manager = Manager::RequestAsync().map_err(|e| e.to_string())?
            .get().map_err(|e| e.to_string())?;
        let sessions = manager.GetSessions().map_err(|e| e.to_string())?;
        for session in sessions {
            let source = session.SourceAppUserModelId().map_err(|e| e.to_string())?;
            if source.to_string().to_ascii_lowercase().contains("spotify") {
                return Ok(session);
            }
        }
        Err("Spotify não encontrado nas sessões de mídia".into())
    }

    pub fn snapshot() -> Result<(String, String, String), String> {
        let session = spotify_session()?;
        let props = session.TryGetMediaPropertiesAsync()
            .map_err(|e| e.to_string())?.get().map_err(|e| e.to_string())?;
        let track = props.Title().map_err(|e| e.to_string())?.to_string();
        let artist = props.Artist().map_err(|e| e.to_string())?.to_string();
        let info = session.GetPlaybackInfo().map_err(|e| e.to_string())?;
        let status = info.PlaybackStatus().map_err(|e| e.to_string())?;
        let state = if status == PlaybackStatus::Playing { "Reproduzindo" }
            else if status == PlaybackStatus::Paused { "Pausado" }
            else { "Parado" };
        Ok((track, artist, state.to_string()))
    }

    pub fn command(action: &str) -> Result<(), String> {
        let session = spotify_session()?;
        let operation = match action {
            "previous" => session.TrySkipPreviousAsync(),
            "next" => session.TrySkipNextAsync(),
            _ => session.TryTogglePlayPauseAsync(),
        }.map_err(|e| e.to_string())?;
        if operation.get().map_err(|e| e.to_string())? {
            Ok(())
        } else {
            Err("Spotify recusou o comando".into())
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MusicWindow::new()?;
    let weak = ui.as_weak();
    ui.on_launch(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_status(SharedString::from(match open_uri("spotify:") {
                Ok(()) => "Solicitação enviada ao Spotify".to_string(),
                Err(e) => e,
            }));
        }
    });
    let weak = ui.as_weak();
    ui.on_open_web(move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_status(SharedString::from(match open_uri("https://open.spotify.com/") {
                Ok(()) => "Abrindo Spotify Web".to_string(),
                Err(e) => e,
            }));
        }
    });
    let weak = ui.as_weak();
    ui.on_search(move |query| {
        if let Some(ui) = weak.upgrade() {
            let query = query.trim();
            if query.is_empty() { ui.set_status("Digite algo para pesquisar".into()); return; }
            let url = format!("https://open.spotify.com/search/{}", encode_query(query));
            ui.set_status(SharedString::from(match open_uri(&url) {
                Ok(()) => format!("Pesquisando: {query}"),
                Err(e) => e,
            }));
        }
    });
    #[cfg(windows)]
    {
        let weak = ui.as_weak();
        ui.on_media_command(move |action| {
            let weak = weak.clone();
            std::thread::spawn(move || {
                let result = media::command(&action);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_status(SharedString::from(match result {
                            Ok(()) => "Comando enviado".to_string(),
                            Err(e) => e,
                        }));
                    }
                });
            });
        });
        let weak = ui.as_weak();
        std::thread::spawn(move || loop {
            let result = media::snapshot();
            if slint::invoke_from_event_loop({
                let weak = weak.clone();
                move || {
                    if let Some(ui) = weak.upgrade() {
                        match result {
                            Ok((track, artist, state)) => {
                                ui.set_track(track.into());
                                ui.set_artist(artist.into());
                                ui.set_playback(state.into());
                            }
                            Err(_) => {
                                ui.set_track("Nenhuma música detectada".into());
                                ui.set_artist("Inicie o Spotify e reproduza uma faixa".into());
                                ui.set_playback("Aguardando sessão de mídia".into());
                            }
                        }
                    }
                }
            }).is_err() { break; }
            std::thread::sleep(Duration::from_secs(2));
        });
    }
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
