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
