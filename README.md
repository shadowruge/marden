# Marden

<p align="center"><img src="assets/marden-logo.png" alt="Logo do Marden" width="160"></p>

Navegador seguro como o Tor Browser, leve, rápido e compatível com Web3.
Casca em **Rust**, motor trocável (Gecko ESR endurecido → Servo no futuro),
processos isolados (aba / rede / cofre / Web3), zero telemetria.

Documentação completa: `docs/arquitetura.md`

## Rodar (Fase 1 — casca mínima)
```bash
cargo run
```
Requer Rust estável (rustup). Testado como alvo: máquina modesta
(dual core, 7 GB RAM, Debian) — metas: instalador < 80 MB,
aba extra < 80 MB, abertura < 1,5 s.

## Fases
1. Casca mínima (este esqueleto) + motor embutido
2. Privacidade: Tor (Arti), anti-fingerprinting, Nova Identidade
3. Web3: cofre + carteira EIP-1193/EIP-6963, IPFS/ENS
4. Endurecimento: atualização assinada, auditoria, builds reproduzíveis

Licença: MPL-2.0
