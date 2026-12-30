# ADR

## ADR-001: O vault é uma pasta de arquivos comuns

**Contexto.** As ideias são lidas e escritas por três lados: o app, agentes de IA pelo MCP e o próprio usuário em outros editores ou no git.

**Decisão.** Nada de banco. Cada ideia é uma pasta com `ideia.json`, tópicos em `.md` e blends em `.html` com `tokens.json`. O app observa a pasta e reage a qualquer mudança.

**Consequências.** Qualquer ferramenta edita o vault e o app acompanha. Não há transação: escrever no meio de uma leitura pode dar JSON incompleto por um instante, e quem lê precisa tolerar isso.

## ADR-002: A lógica do vault mora no `@mocha/core`

**Contexto.** App e MCP precisam do mesmo formato. Duas implementações divergiriam no primeiro detalhe.

**Decisão.** `packages/core` tem a classe `Vault` sobre a interface `VaultFs`. O app implementa a interface com comandos do Tauri, o MCP com `node:fs`. O Rust só oferece primitivas de disco.

**Consequências.** Uma regra nova vale para app e agente ao mesmo tempo. O `core` não pode importar React, Tauri nem Node fora de `node.ts`.

## ADR-003: Cada versão de blend tem origem própria

**Contexto.** O HTML de um blend é escrito por um agente e roda dentro do app. Com `allow-same-origin`, ele alcançaria o app; sem, o WebKitGTK não carrega o `tokens.css` nem os assets da tela.

**Decisão.** O protocolo `mocha://` serve cada versão em `mocha://v<n>.<slug em hex>/`, que só enxerga a pasta daquela versão, e o iframe usa `allow-scripts allow-same-origin` relativo a essa origem.

**Consequências.** O blend carrega o que é seu e não lê o resto do vault. No Windows o WebView2 não aceita host por versão, e lá o blend fica com a origem do vault inteiro.

## ADR-004: Briefing em CodeMirror 6 com live preview

**Contexto.** O briefing é markdown que agentes leem e escrevem. Um editor WYSIWYG guardaria outro formato ou reescreveria o arquivo.

**Decisão.** CodeMirror 6 com decorações de live preview, no estilo do Obsidian: o arquivo continua markdown puro e só a vista muda.

**Consequências.** O que o agente escreve aparece igual no editor, e o que o usuário escreve chega igual ao agente. Imagens e listas são decorações mantidas à mão em `src/editor/live-preview.ts`.

## ADR-005: O MCP vê as telas pelo Chrome do sistema, por CDP direto

**Contexto.** O agente escrevia telas sem ver o resultado: erros de layout (bloco espremido, conteúdo estourando a largura do celular) só apareciam quando o usuário abria o app. O print das capas sai do WebKitGTK dentro do Tauri, que o MCP, um processo Node à parte, não alcança.

**Decisão.** `ver_tela` e `inspecionar_tela` abrem um Chrome do sistema sem janela e falam com ele pelo protocolo de depuração num pipe (`--remote-debugging-pipe`), com um cliente próprio de umas 150 linhas em `packages/mcp/src/chrome.ts`. Foram considerados o `puppeteer-core` e o `playwright-core`: das seis chamadas do protocolo que bastam (abrir aba, tamanho da tela, navegar, avaliar, print, fechar), eles resolveriam pouco e trariam dependências que o esbuild precisa contornar. Baixar um navegador próprio foi descartado pelo tamanho.

**Consequências.** Sem dependência nova e o MCP continua um arquivo só. Precisa de um Chrome ou Chromium na máquina (`MOCHA_CHROME` aponta outro). A tela é medida no Chromium e o app mostra no WebKitGTK: diferenças de motor podem aparecer em detalhes de fonte e de CSS novo.

## ADR-006: Partes montadas por um `partes.js` gerado

**Contexto.** Markup que se repete entre telas (mapa, barra de status, cabeçalho) era copiado em cada tela: mudar um pedaço era mexer em todas, e o agente só mantinha as cópias iguais gerando as telas por script.

**Decisão.** Cada parte é um `partes/<nome>.html`, e o mocha gera um `partes.js` com o conteúdo delas embutido, que troca cada `<mocha-parte nome="...">` da tela pela parte quando a página carrega, com atributos como parâmetros e o conteúdo da tag num `<slot>`. Montar no protocolo `mocha://` e no MCP foi descartado: a tela deixaria de abrir sozinha num navegador e a lógica iria para o Rust.

**Consequências.** A tela continua um HTML sem build que abre direto no navegador, mas depende de JavaScript para mostrar as partes, e o HTML lido por outro agente traz `<mocha-parte>` em vez do markup (ele lê as partes em `partes/`). O `partes.js` segue a regra dos gerados: o app e o MCP regeneram, ninguém edita.

## ADR-007: Ícones de uma biblioteca escolhida, pelo Iconify, como variáveis do `tokens.css`

**Contexto.** O design precisa usar os mesmos ícones do projeto que vai implementá-lo, e o agente não tinha de onde tirar ícones sem desenhar à mão ou depender de outra ferramenta.

**Decisão.** A biblioteca fica em `icons` no `tokens.json`, como prefixo do Iconify, que reúne as bibliotecas usadas pelos projetos (Material Design Icons, Lucide, Tabler, Phosphor…) numa API só. `adicionar_icone` baixa o SVG para `icones/` e o `tokens.css` expõe cada um como `--icon-<nome>` em data URI, que funciona igual no iframe do app, no `file://` e no Chrome do MCP. Foram descartados um pacote de ícones embutido (de uma biblioteca só, e pesado) e `url()` para o arquivo (máscara CSS com `url()` de outro arquivo esbarra em CORS no `file://`).

**Consequências.** Buscar e baixar precisam de internet; o blend guarda o SVG e depois funciona sem rede. Trocar de biblioteca não converte os ícones já guardados.

## ADR-008: Rust e GPUI no lugar de Tauri e React

**Contexto.** O app precisa ficar leve e rodar no Linux e no Windows. A lista de ideias ocupava ~280 MB com a webview, e cada sessão de agente abre um servidor MCP em Node: 21 deles somavam ~865 MB. O about, o tri e o leb já usam Rust com GPUI.

**Decisão.** Tudo passa para um workspace Rust na raiz: `crates/core` (regras), `crates/infra` (disco, web, Chrome, MCP) e `crates/app` (terminal e, depois, a janela em GPUI). O formato do vault não muda. A troca vem por partes: core, MCP e terminal primeiro, janela depois. `packages/` e `apps/` continuam valendo até a janela nova cobrir o que o app faz, e aí saem. Esta decisão substitui o ADR-002.

**Consequências.** Até o fim da migração há duas implementações do formato, e uma regra nova entra nas duas. O MCP novo foi comparado com o antigo em todas as ideias e versões de um vault real (370 leituras e 51 escritas), e só mudaram textos de erro e o recorte do trecho na busca; o `verificar_blend` novo também regenera o `partes.js`. Medido na build release: 3 MB parado contra 34 MB, 8 MB depois de usado contra 120 MB, e a lista de ideias em 8 ms contra 180 ms.

## ADR-009: O core só depende de bibliotecas de dados

**Contexto.** O core dos outros apps em Rust só importa `thiserror`. Aqui o domínio é um formato de arquivo: JSON, HTML e CSS lidos por texto, nomes ordenados como as pessoas esperam e datas.

**Decisão.** O core usa `serde`, `serde_json`, `regex`, `jiff`, `percent-encoding`, `icu_collator` e `icu_normalizer`. Disco e rede entram pelos ports `Store` e `Web`, que a infra implementa.

**Consequências.** Os tipos do domínio já são o que está no disco, sem uma segunda cópia deles na infra. O core continua sem saber de disco, rede, Chrome ou interface.

## ADR-010: Terminal e MCP no mesmo binário

**Contexto.** Outros programas usam o mocha: agentes por MCP, e scripts que querem listar ideias, conferir um blend ou tirar um print.

**Decisão.** `mocha mcp` serve os agentes, com as mesmas ferramentas de antes, e `mocha listar`, `ler`, `verificar` e `print` atendem o terminal, com `--json`. Os dois chamam os mesmos casos de uso do core. API local e SDK ficaram de fora: nada os usaria hoje. Apagar continua só no app.

**Consequências.** O Node deixa de ser necessário para o MCP. No Linux o Chrome abre por um `sh` que apaga o perfil temporário quando o navegador fecha, mesmo que o mocha morra; no Windows os canos vão por `--remote-debugging-io-pipes`.

## ADR-011: O visor mostra o blend pelo Chrome, em imagem

**Contexto.** GPUI não desenha HTML. Embutir o WebKitGTK prenderia o app ao Linux, e no Wayland a webview não entra numa janela que não seja GTK. O app vai para o Windows também, e o MCP já usa o Chrome do sistema para ver as telas.

**Decisão.** O visor mostra um print da tela e só liga a transmissão ao vivo quando o usuário interage: o Chrome manda quadros JPEG por CDP e recebe ponteiro, rolagem e texto pelo mesmo pipe. Um protótipo em GPUI mostrou uma página simples, rolando, a 48 a 60 quadros por segundo em 1440×900 com uma GPU Intel UHD 630.

**Consequências.** O usuário e o agente passam a ver a tela no mesmo motor, e o HTML de um agente nunca roda dentro do processo do app. Com a tela viva são ~100 MB da janela e ~400 MB do Chrome, que fecha depois de dois minutos parado. O app exige um Chrome, Chromium, Brave ou Edge instalado. Durante a rolagem a decodificação dos quadros ocupa perto de um núcleo.

## ADR-012: O agente vê o movimento e usa a tela

**Contexto.** O agente escrevia animação e JS sem ver o resultado: só recebia um print parado. Nas versões mais novas de 35 ideias não havia nada que se arrasta, e as durações das animações eram soltas. Quem usa o mocha é dev, não designer, e depende do agente para acertar isso.

**Decisão.** `ver_animacao` segura as animações CSS, as da Web Animations e as de SVG no primeiro quadro, leva cada uma a instantes exatos e devolve uma tira enquadrada no que se move. O que é desenhado por JS quadro a quadro não dá para segurar, e sai em tempo real, com aviso. `usar_tela` manda entrada de verdade pelo Chrome, inclusive o arrastar nativo do HTML5. `gerar_icone_app` grava o ícone nos formatos que os aplicativos do usuário usam. As regras ficam nos tópicos `movimento` e `desenho` do guia. Tudo isso só existe no MCP em Rust.

**Consequências.** Uma chamada devolve uma imagem só, com todos os quadros ou passos, em vez de uma por quadro. O guia recomenda durações e propriedades que não pesam, e a ferramenta avisa quando a tela foge disso.

## ADR-013: Peças de interação por atributo, num arquivo gerado

**Contexto.** Modal, gaveta, menu, abas e listas que se arrastam eram JS escrito do zero em cada tela, quando existiam. Quem pede o design não é designer, e o agente acertava o visual sem acertar foco, teclado e movimento.

**Decisão.** O mocha grava um `interacao.js` na versão que o usa, como faz com o `partes.js`. Ele liga cada comportamento por atributo (`data-abre`, `data-gaveta`, `data-abas`, `data-ordenar`, `data-avisa`, `data-entrada`) e traz dentro o SortableJS e um recorte do Motion com só o que usa a Web Animations. Os tokens ganharam `durations` e `easings`, que as peças leem. O usuário aprovou embutir as duas bibliotecas; as licenças (MIT) estão em `crates/core/src/blend/pieces/LICENSES`.

**Consequências.** São ~70 KB por versão que usa as peças, e a tela continua abrindo sem internet. Como o movimento passa pela Web Animations, o `ver_animacao` segura cada quadro. O verificador cobra atributo sem script ou sem alvo e duração solta.

## ADR-014: A janela tem três lugares e uma barra

**Contexto.** No app antigo a tela dividia a largura com o briefing e a lista: numa janela de 1440 px sobravam ~440 px para ela.

**Decisão.** A janela, em GPUI Kit como o about, tem home, ideia e tela, e a trilha do cabeçalho leva de um ao outro. Só dentro de uma tela, ou de uma página da ideia, existe lateral. A busca (Ctrl K) começa pelo que é do lugar. Os projetos saem dos nomes ("corvo — janela de git"), sem campo novo no vault. As listas mostram prints pequenos guardados em cache e só a tela aberta fica viva. Quando o ponteiro sai, a janela espera a animação de entrada, segura as animações e os quadros de JS da página e mostra uma foto final. O congelamento do Chrome (`Page.setWebLifecycleState`) foi descartado: a página não volta dele.

**Consequências.** A janela nova ainda não edita o briefing, não junta referências e não tem instalador: o app antigo continua instalado até ela cobrir isso.

## ADR-015: Dois executáveis

**Contexto.** O ADR-010 pôs terminal e MCP no mesmo binário. Com a janela junto, cada servidor MCP passou de 3 MB para 11 MB parado, porque carrega o GPUI e as bibliotecas gráficas, e o about mantém uns 20 abertos. No Windows, um executável só ou abre um terminal atrás da janela ou não escreve no terminal.

**Decisão.** `mocha` é o terminal e o MCP; `mocha-window` é a janela. `mocha` sem comando e `mocha abrir` chamam o `mocha-window` que está na mesma pasta.

**Consequências.** O instalador leva os dois juntos. O uso continua um comando só.
