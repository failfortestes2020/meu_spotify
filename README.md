# TODIOX Music 0.3 — Spotify WebView2

Aplicativo Windows experimental em Rust + Wry/WebView2. **Não exige o Spotify desktop aberto.**

## Recursos
- Uma única janela WebView2 dedicada ao Spotify Web Player.
- Usa o perfil padrão gerenciado pelo WebView2; persistência de login precisa ser verificada.
- Janela única, sem atalhos personalizados nesta versão de compatibilidade.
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
- O WebView2 Runtime deve estar instalado.
- Alguns fluxos de autenticação podem usar outros domínios; a política de navegação pode precisar ser ajustada conforme os testes.
- Não há bloqueio de anúncios, bypass de DRM ou download de áudio.
- Código publicado, mas ainda não compilado em Windows neste ambiente.
