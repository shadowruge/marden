# Contribuindo com o Marden

Obrigado pelo interesse! O Marden está na Fase 1: casca mínima em
Rust, motor trocável atrás da interface `Engine`.

## Antes de codar

1. Leia `docs/arquitetura.md` — as decisões de segurança e leveza
   moram lá.
2. Para mudanças grandes (motor, rede, cofre/Web3), abra uma issue
   antes, para alinharmos o desenho.
3. Falhas de segurança **não** vão para issue pública: veja
   `SECURITY.md`.

## Ambiente

```bash
# Rust estável via rustup: https://rustup.rs
cargo run
cargo check
cargo test
```

Meta de leveza: deve rodar bem em máquina modesta (dual core,
7 GB RAM, Debian). Evite dependências pesadas sem justificativa.

## Regras da casa

- Nada de telemetria, analytics ou chamadas de rede escondidas.
- Nada de segredos no código ou nos commits (chaves, tokens, `.env`).
- Commits pequenos e descritivos; um assunto por commit.
- Licença do projeto: MPL-2.0.
