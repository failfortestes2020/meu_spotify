# TODIOX Music 0.2

Mini player experimental para Spotify no Windows, escrito em Rust com Slint.

## Recursos
- Abre o Spotify instalado (`spotify:`) ou Spotify Web.
- Pesquisa no Spotify Web.
- Lê título, artista e status da reprodução usando **Global System Media Transport Controls** (GSMTC) do Windows.
- Envia play/pause, próxima e anterior para a sessão de mídia do Spotify.
- Atualiza os metadados a cada 2 segundos.
- Não embute Chromium/WebView2 e não reproduz áudio independentemente.

## Executar
No Windows 10/11, com Rust/Cargo instalado:

```powershell
git pull origin main
cargo test
cargo run --release
```

O Spotify precisa estar instalado e em reprodução para fornecer uma sessão de mídia. Os recursos GSMTC dependem da disponibilidade da sessão e das permissões do Windows.

**Ainda não implementados:** capa real, volume, bandeja do sistema.

**Status de validação:** alterações publicadas no GitHub; compilação Windows ainda precisa ser testada localmente.
