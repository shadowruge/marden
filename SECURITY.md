# Política de Segurança — Marden

O Marden é um navegador focado em privacidade. Segurança aqui não é
recurso extra: é o produto.

## Como reportar uma vulnerabilidade

**Não abra uma issue pública** para falhas de segurança.

Use o canal privado do GitHub: aba **Security** do repositório →
**Report a vulnerability** (Private Vulnerability Reporting).
Se esse canal ainda não estiver ativo, avise o mantenedor por um
canal privado antes de divulgar qualquer detalhe.

Inclua no relatório, se possível:

- versão/commit afetado e sistema operacional;
- passos para reproduzir (sem dados pessoais de terceiros);
- impacto esperado (ex.: vazamento de IP, quebra de isolamento
  entre abas, assinatura Web3 sem confirmação).

## Escopo e estado atual

O projeto está na **Fase 1 (casca mínima, motor ainda em stub)**.
Ainda não é um navegador para uso diário nem substitui o Tor Browser.
Relatos sobre a casca, a interface `Engine` e a documentação de
arquitetura já são bem-vindos.

Não há programa de recompensas (bug bounty) neste momento.

## Princípios que um relatório pode cobrar

- Zero telemetria; logs só locais.
- A casca nunca executa código de sites; motor em processo isolado.
- Pedido Web3 nunca assina direto: sempre confirmação visual no cofre.
- HTTPS-only por padrão; DNS dentro do Tor no modo Tor (Fase 2).
