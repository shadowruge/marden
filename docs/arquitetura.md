# Marden — navegador seguro, leve e Web3: documentação de criação

> Documento de arquitetura e roteiro de construção, preparado para Izaias em 22/12/2026.
> Objetivo: um navegador diferente dos atuais — seguro como o **Tor Browser** (privacidade por padrão), escrito em linguagem leve e portável, com baixo consumo de memória, rápido, e compatível com Web3.
> Nome do projeto, escolhido por Izaias em 22/12/2026: **Marden**.

---

## 1. A verdade que decide o projeto inteiro

Um navegador tem duas metades muito diferentes:

1. **A casca (shell)** — janela, abas, barra de endereço, favoritos, configurações, carteira Web3. Isso uma pessoa constrói em semanas/meses.
2. **O motor (engine)** — interpreta HTML, CSS e JavaScript, desenha a página, roda vídeo, WebGL etc. Isso é o trabalho de **milhões de linhas de código** (Chromium ≈ 15 milhões, Gecko/Firefox ≈ 5,4 milhões, WebKit ≈ 4,6 milhões) e anos de equipe.

**Conclusão prática:** "criar do zero" de forma viável = construir a casca do zero, com arquitetura própria de segurança/privacidade/Web3, sobre um motor aberto existente. Escrever o motor do zero (como o Ladybird está fazendo, com equipe paga e anos de trabalho) é um projeto de longo prazo, não o ponto de partida.

### Motores candidatos (estado em dezembro/2026)

| Motor | Linguagem | Situação | Serve para nós? |
|---|---|---|---|
| **Servo** | Rust | Motor embutível (WebView API), sob Linux Foundation Europe; ainda não é navegador de uso diário, falha em sites complexos | **Melhor aposta de longo prazo**: Rust, leve, feito para embutir |
| **Ladybird** | C++ migrando para Rust | Motor do zero, alpha para Linux/macOS desde 23/11/2026; sem garantias de segurança por enquanto | Observar; jovem demais para base segura |
| **Gecko (Firefox ESR)** | C++/Rust | É a base do Tor Browser; maduro, auditado | **Melhor aposta imediata** para segurança tipo Tor |
| **Blink (Chromium/CEF)** | C++ | Maduro, mas pesado e controlado pelo Google | Evitar: memória alta, telemetria/serviços Google difíceis de remover por completo |
| **WebView do sistema** (Tauri/Wry) | varia | Usa o motor do SO (WebView2/Edge no Windows, WebKit no macOS/Linux) | Leve, mas cada sistema se comporta diferente → fingerprint e segurança inconsistentes. Não serve para "seguro como Tor" |

### Estratégia recomendada em duas trilhas

- **Trilha A (produto usável rápido):** casca própria + Gecko ESR endurecido (mesma receita do Tor Browser) + Tor embutido + camada Web3 isolada. Você entrega algo seguro e utilizável.
- **Trilha B (diferencial de verdade):** acompanhar/contribuir com o Servo e, quando ele amadurecer, trocar o motor mantendo a mesma casca. Aí o navegador vira 100% Rust, leve de verdade e diferente de todos.

A casca deve ser escrita de forma que o motor seja **trocável** (interface única `Engine`), para a Trilha B não exigir reescrever tudo.

---

## 2. Linguagem: Rust

Rust é a escolha que atende todos os requisitos ao mesmo tempo:

- **Leve e rápida:** compila para código nativo, sem coletor de lixo, sem runtime pesado. Binários pequenos, consumo de memória baixo.
- **Segura:** segurança de memória garantida pelo compilador — elimina a classe de falhas mais explorada em navegadores (buffer overflow, use-after-free) sem custo de desempenho.
- **Portável ("fácil digestão para qualquer sistema"):** compila para Linux, Windows, macOS, Android e até WebAssembly a partir do mesmo código.
- **Ecossistema certo:** Servo, Stylo (CSS do Firefox), Arti (implementação do Tor em Rust, do próprio Tor Project) e as principais bibliotecas de criptografia/Web3 são Rust.

Alternativas descartadas: Go (coletor de lixo, binários maiores, pausa de GC), C/C++ (inseguro por padrão), JavaScript/Electron (pesado — é o oposto do objetivo), Zig (promissora, mas ecossistema pequeno).

**Interface gráfica:** Rust + `egui` ou `slint` (leves, nativos, sem Electron). Evitar interface em HTML/JS dentro do próprio navegador — a interface não pode ser atacada pelo conteúdo web.

---

## 3. Arquitetura (visão geral)

```
┌─────────────────────────────────────────────────────────┐
│  CASCA (Rust) — janela, abas, barra de endereço         │
│  Nunca executa código de sites. Sem telemetria.         │
├──────────────┬──────────────┬──────────────┬────────────┤
│  MOTOR       │  REDE        │  COFRE       │  WEB3      │
│  (processo   │  (processo   │  (processo   │  (processo  │
│   isolado    │   isolado)   │   isolado)   │   isolado) │
│   por aba)   │              │              │            │
│              │  Tor (Arti)  │  Senhas,     │  Carteira, │
│  HTML/CSS/JS │  DNS seguro  │  chaves,     │  IPFS, ENS │
│  sandbox     │  HTTPS-only  │  favoritos   │  assinatura│
└──────────────┴──────────────┴──────────────┴────────────┘
        Comunicação entre processos: mensagens tipadas,
        mínimas e validadas (nada de memória compartilhada livre)
```

### Princípios inegociáveis

1. **Separação de processos:** cada aba/site roda em processo próprio, em sandbox do sistema operacional (seccomp/landlock no Linux, AppContainer no Windows, sandbox do macOS). Se um site explorar o motor, ele cai numa caixa vazia: sem arquivos, sem rede direta, sem chaves.
2. **A casca é burra de propósito:** ela não interpreta HTML/JS de sites, não carrega fontes remotas, não tem plugins. Quanto menos código privilegiado, menor a superfície de ataque.
3. **Rede só pelo processo de rede:** o motor nunca fala direto com a internet; pede ao processo de rede, que aplica Tor/HTTPS/regras. Assim nenhum site "fura" o proxy (regra nº 1 do Tor Browser: *proxy obedience*).
4. **Cofre separado:** senhas e chaves privadas vivem em processo próprio, criptografadas em repouso (Argon2id + XChaCha20-Poly1305 ou AES-GCM), destravadas só com a senha do usuário. O motor e os sites **nunca** veem a chave — só pedem "assine isto" e o usuário confirma numa tela da casca.
5. **Sem telemetria, sem conta, sem sincronização obrigatória.** Se um dia houver sincronização, é criptografada de ponta a ponta e opcional.
6. **Atualização assinada e automática:** navegador desatualizado é navegador inseguro. Atualizações com assinatura criptográfica verificada antes de instalar.

---

## 4. Segurança e privacidade estilo Tor Browser

O Tor Browser não é seguro só por usar a rede Tor. Ele combina **anonimato de rede + anti-fingerprinting + isolamento de estado**. Copiar essa receita:

### 4.1 Rede
- **Tor embutido** (Arti, a implementação em Rust) como modo padrão ou modo "privado" de um clique.
- **Isolamento de circuito por site:** cada domínio usa um circuito Tor diferente; um rastreador em dois sites não consegue ligar as visitas pelo IP de saída.
- **DNS sempre dentro do Tor** (nunca vazar consulta DNS para o provedor local).
- **HTTPS-only:** HTTP só com aviso explícito; HSTS pré-carregado.
- **WebRTC desligado ou forçado pelo Tor** (WebRTC vaza IP local — falha clássica).
- Suporte a **.onion** nativo.

### 4.2 Anti-fingerprinting (todos os usuários iguais)
A ideia central do Tor: em vez de valores aleatórios, **todo mundo reporta os mesmos valores**, virando uma multidão indistinguível.
- User-Agent idêntico para todos os usuários da mesma versão.
- **Letterboxing:** margens na janela para o tamanho reportado cair em faixas padronizadas.
- Fuso horário reportado como UTC; idioma padronizado.
- Fontes: só um conjunto fixo embutido, nunca as fontes do sistema.
- Canvas/WebGL: leitura bloqueada ou uniformizada.
- APIs que identificam o aparelho (bateria, sensores, `navigator.hardwareConcurrency` etc.): removidas ou uniformizadas.
- Sem extensões por padrão (extensão = fingerprint + superfície de ataque). Se houver, lista curta e auditada.

### 4.3 Isolamento de estado
- Cookies, cache e armazenamento **particionados por site da barra de endereço** (first-party isolation): o rastreador embutido em dois sites vê duas identidades sem relação.
- **Nada gravado em disco** no modo privado: histórico, cache e cookies só na memória, apagados ao fechar.
- Botão **"Nova identidade"**: fecha abas, apaga estado e troca circuitos de uma vez.
- **Níveis de segurança** (como o slider do Tor): Padrão / Mais seguro (JS desligado fora de HTTPS, mídia click-to-play) / Máximo (JS desligado, fontes e símbolos limitados).

### 4.4 O que NÃO prometer
- Tor não protege quem faz login com a própria conta, baixa e abre arquivos fora do navegador, ou usa o navegador para tudo misturando identidade real e anônima.
- Segurança "como o Tor" exige manutenção contínua: acompanhar correções do motor e do Tor toda semana. Sem isso, a promessa vira risco.

---

## 5. Leveza e desempenho (metas mensuráveis)

Definir metas numéricas desde o dia 1 e medir a cada versão:

| Métrica | Meta inicial |
|---|---|
| Instalador | < 80 MB |
| Memória com 1 aba simples | < 250 MB |
| Memória por aba extra | < 80 MB (abas em segundo plano "congelam"/descarregam) |
| Abertura a frio | < 1,5 s em máquina modesta (dual core, 7 GB) |
| CPU parado | ~0% (sem telemetria, sem sincronização em fundo) |

Técnicas: descarte agressivo de abas inativas (guardar só o estado, recarregar ao voltar), bloqueio de rastreadores e autoplay por padrão (menos rede, menos CPU), decodificação de imagem/vídeo por hardware quando houver, e nada de serviços em segundo plano.

**Teste de realidade:** a máquina de referência do projeto deve ser modesta (ex.: dual core, 7 GB de RAM, sem GPU, Debian). Se roda bem nela, roda bem em qualquer lugar.

---

## 6. Web3 sem abrir buraco de segurança

Web3 é onde navegadores "cripto" costumam falhar: carteira embutida no mesmo processo da página = site malicioso tentando roubar assinatura. Desenho seguro:

### 6.1 Carteira isolada
- Chaves no **cofre** (processo separado, seção 3), nunca acessíveis ao JavaScript da página.
- A página conversa com a carteira pelo padrão **EIP-1193** (`provider.request({method, params})`) e descoberta de carteiras **EIP-6963** — compatível com dApps existentes sem inventar protocolo.
- **Toda assinatura exige confirmação visual na casca**, mostrando em linguagem simples: qual site pede, o que será assinado, valor, rede e taxa estimada. Sem confirmação, nada assina. Nunca "assinar automaticamente".
- Permissões por site e por conta, revogáveis; o site só vê o endereço que o usuário liberou para ele.
- Frase-semente gerada e exibida **só na casca**, nunca numa página web; aviso permanente contra digitar a frase em sites.

### 6.2 Redes e protocolos
- **IPFS:** resolver `ipfs://` e `ipns://` via gateway local embutido (nó leve) ou gateway público configurável — com aviso de que gateway público vê o que você acessa; o ideal é nó local.
- **ENS e nomes descentralizados:** resolver `nome.eth` para conteúdo IPFS/site, com verificação.
- **RPC:** o usuário escolhe o nó (padrão: provedores públicos sem rastreamento, ou nó próprio). Nunca um RPC único da empresa por trás coletando tudo — e, no modo Tor, RPC também passa pelo Tor.
- **Redes:** começar por Ethereum e redes compatíveis (EVM); Bitcoin via carteira separada depois. Suporte a hardware wallet (Ledger/Trezor) como meta.

### 6.3 Conflito honesto: anonimato × Web3
Endereço de carteira é um identificador permanente. Usar a mesma carteira no modo Tor liga suas atividades on-chain à sessão anônima. O navegador deve **avisar isso na tela** e, no modo privado/Tor, exigir confirmação extra (ou bloquear a carteira por padrão, liberando só se o usuário insistir sabendo do risco).

---

## 7. Roteiro de construção (fases)

### Fase 0 — Decisões (1–2 semanas)
- Nome, licença (recomendado: MPL-2.0 ou GPL-3.0, como Firefox/Servo), repositório público.
- Escolher a trilha inicial (A: Gecko ESR / B: Servo experimental) e registrar a decisão.
- Definir metas de memória/desempenho da seção 5.

### Fase 1 — Casca mínima (1–2 meses)
- Janela Rust (egui/slint), abas, barra de endereço, voltar/avançar/recarregar.
- Motor embutido atrás da interface `Engine`; processo por aba com sandbox básica.
- Processo de rede com HTTPS-only e bloqueio de rastreadores (listas EasyList/EasyPrivacy).
- **Entrega:** navegador que abre sites reais, leve, sem conta e sem telemetria.

### Fase 2 — Privacidade (1–2 meses)
- Arti (Tor em Rust) embutido: modo Tor, isolamento de circuito por site, DNS no Tor, .onion.
- Anti-fingerprinting: user-agent uniforme, letterboxing, fontes fixas, UTC, canvas/WebGL uniformizados.
- Particionamento de cookies/cache, modo privado sem disco, botão Nova Identidade, níveis de segurança.
- **Entrega:** comparável ao Tor Browser nos testes públicos de fingerprint (ex.: Cover Your Tracks, BrowserLeaks).

### Fase 3 — Web3 (1–2 meses)
- Cofre criptografado + carteira EVM (EIP-1193/EIP-6963), confirmação visual de assinatura.
- IPFS (`ipfs://`) com nó local leve; ENS.
- Avisos de conflito anonimato × carteira.
- **Entrega:** dApps funcionam, chave nunca toca a página.

### Fase 4 — Endurecimento e lançamento
- Atualização automática assinada; canal de correções de segurança rápido.
- Testes: WPT (compatibilidade web), fuzzing do código próprio, auditoria externa antes de divulgar como "seguro".
- Builds reproduzíveis (qualquer um confere que o binário veio do código publicado).
- Instaladores Linux (Flatpak/AppImage/.deb), Windows e macOS; Android depois.

### Contínuo (para sempre)
- Acompanhar correções de segurança do motor e do Tor **toda semana** e republicar rápido.
- Publicar notas de versão e relatórios de transparência (o que foi pedido por autoridades etc., se um dia houver).

---

## 8. Riscos e armadilhas

1. **Manutenção de segurança é o produto.** Um navegador seguro abandonado por 3 meses vira armadilha. Se não houver fôlego para atualizar sempre, melhor não lançar como "seguro".
2. **Compatibilidade web:** sites de banco, vídeo com DRM (Widevine) e serviços grandes podem não funcionar em motor alternativo. Avisar o usuário com honestidade; DRM é decisão de licenciamento, não só técnica.
3. **Fingerprint pela casca:** se cada instalação tiver configurações únicas, o anti-fingerprinting morre. Padrões iguais para todos; opções avançadas com aviso.
4. **Carteira = alvo:** quem embute carteira vira alvo de phishing. Confirmação visual clara e educação do usuário são parte do recurso, não enfeite.
5. **Não reinventar criptografia:** usar bibliotecas auditadas (RustCrypto, ring, Arti). Criptografia caseira é proibida neste projeto.
6. **Marca e lei:** não usar nome/logo que confunda com Tor/Firefox; deixar claro que é projeto independente. Verificar licenças de tudo que for embutido (listas de bloqueio, fontes, motor).

---

## 9. Referências para estudar

- **Tor Browser — design e requisitos:** https://people.torproject.org/~weasel/tor-web-underlay/projects/torbrowser/design/
- **Arti (Tor em Rust):** projeto do Tor Project — buscar "Arti Tor Rust" na documentação oficial do Tor.
- **Servo (motor Rust embutível):** https://servo.org — documentação de embedding/WebView.
- **Ladybird (motor do zero, alpha 2026):** acompanhar como referência de escopo real de um motor próprio.
- **EIP-1193 (provider Ethereum):** https://eips.ethereum.org/EIPS/eip-1193
- **EIP-6963 (descoberta de carteiras):** especificação no repositório de EIPs do Ethereum.
- **IPFS / Kubo e ENS:** documentação oficial de cada projeto.
- **Web Platform Tests (WPT):** suíte oficial de compatibilidade web.
- **Cover Your Tracks (EFF) e BrowserLeaks:** para medir fingerprint de verdade, não no achismo.

---

## 10. Resumo em uma página

- **Linguagem:** Rust (leve, rápida, segura, roda em tudo).
- **Motor:** não escrever do zero agora — Gecko ESR endurecido para entregar já (receita do Tor), Servo como futuro 100% Rust; casca com motor trocável.
- **Arquitetura:** processos isolados (aba, rede, cofre, Web3), casca burra, sandbox do SO, comunicação mínima entre processos.
- **Privacidade:** Tor (Arti) embutido, circuito por site, anti-fingerprinting por uniformidade, estado particionado, nada em disco no modo privado, Nova Identidade, níveis de segurança.
- **Leveza:** metas numéricas (instalador < 80 MB, aba < 80 MB extra), abas inativas descarregadas, zero telemetria/serviços em fundo, testado em máquina modesta.
- **Web3:** carteira no cofre isolado, EIP-1193/EIP-6963, assinatura só com confirmação visual, IPFS/ENS, RPC escolhido pelo usuário, aviso honesto do conflito com anonimato.
- **Compromisso:** atualização assinada e rápida para sempre — é isso que mantém o navegador seguro de verdade.

---

## 11. Módulo de IA — navegação com inteligência artificial (adicionado em 22/12/2026)

Pergunta do Izaias: "o nosso projeto é compatível com navegação de inteligência artificial?" Resposta: **sim, por desenho** — a arquitetura de processos isolados já prevê a IA como mais um processo separado, sem acesso ao cofre, às senhas ou às outras abas.

### O que a IA faz no Marden
- **Assistente de leitura:** resumir, explicar, traduzir e responder sobre a aba aberta.
- **Agente navegador:** o usuário pede um objetivo ("compare estes produtos", "ache o voo mais barato") e o agente abre abas, lê e traz o resultado.
- **Automação segura:** formulários repetitivos, acompanhamento de preços, organização de favoritos/histórico por assunto.

### Regras de segurança (inegociáveis)
1. **Processo isolado:** a IA enxerga só a página liberada pelo usuário; nunca senhas, chaves da carteira Web3 ou outras abas.
2. **Confirmação visual:** qualquer ação com dinheiro, login, envio de dados ou assinatura passa pela tela de confirmação da casca — a IA pede, o usuário aprova.
3. **Local primeiro:** modelo pequeno no próprio aparelho (1,5–3B em máquina modesta); nada sai do computador.
4. **Nuvem só com clique explícito,** mostrando o que será enviado; **bloqueada no modo Tor** por padrão (IA na nuvem briga com anonimato).
5. **Sem treino com dados do usuário:** navegação nunca vira dado de treinamento.
6. **Registro auditável:** tudo que o agente fez fica num histórico local que o usuário pode ver e apagar.

### Integração com o Escritório Modular
O Marden pode ser a "mão" navegadora dos agentes especialistas do Escritório Modular (marketing/vendas primeiro), sempre com permissão por tarefa e registro das ações.

### Roteiro
- **Fase 5 — IA:** assistente de leitura local → agente navegador com confirmações → integração MCP com agentes externos autorizados pelo usuário.
