# TODIOX Music

Launcher experimental para Spotify no Windows, escrito em Rust e com interface Slint.

## Funcionalidades

- Abre o Spotify instalado pelo protocolo `spotify:`.
- Abre o Spotify Web no navegador padrão.
- Pesquisa artistas e músicas por URL do Spotify Web.
- Não embute Chromium/WebView2, não reproduz áudio e não exige credenciais Spotify.

**Importante:** o consumo do launcher não inclui a memória do Spotify nem do navegador aberto. O protocolo `spotify:` requer o aplicativo Spotify instalado e registrado no Windows.

## Requisitos

Windows 10/11 e Rust com Cargo.

## Executar

```powershell
cargo test
cargo run --release
```

## Próximas etapas

Controles multimídia do Windows (SMTC), integração com bandeja e testes de consumo real de memória.
