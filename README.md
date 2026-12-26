# TODIOX Music 0.3 — Spotify WebView2

Aplicativo Windows experimental em Rust + Wry/WebView2. **Não exige o Spotify desktop aberto.**

## Recursos
- Uma única janela WebView2 dedicada ao Spotify Web Player.
- Perfil persistente em `%LOCALAPPDATA%\\TODIOX\\Music\\WebView2` para manter login e cache.
- F11 alterna janela normal e compacta; F5 recarrega; Ctrl+Home retorna à página inicial.
- Links fora dos domínios principais do Spotify abrem no navegador padrão.
- Sem Electron, sem janela adicional de interface HTML, sem múltiplas abas.

## Testar no Windows
```powershell
git pull origin main
cargo check
cargo test
cargo run --release
```

## Limitações e próximos testes
- **Compatibilidade de DRM e reprodução não garantida:** confirme login e áudio no seu PC.
- O consumo de memória deve incluir o processo `todiox-music.exe` e os processos `msedgewebview2.exe` associados.
- F11 ajusta o tamanho da janela, **não** substitui a interface responsiva do Spotify.
- O WebView2 Runtime deve estar instalado.
- Alguns fluxos de autenticação podem usar outros domínios; a política de navegação pode precisar ser ajustada conforme os testes.
- Não há bloqueio de anúncios, bypass de DRM ou download de áudio.
- Código publicado, mas ainda não compilado em Windows neste ambiente.
