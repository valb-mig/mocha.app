# Arquitetura

```
apps/desktop          Tauri 2 + React 19 + Vite + Tailwind 4
  src-tauri/          disco preso ao vault, watcher, protocolo mocha:// dos iframes
  src/editor/         CodeMirror 6 com live preview
  src/screens/        ideias, ideia (briefing e blends), escolha do vault
packages/core         formato do vault; usado pelo app e pelo MCP
packages/mcp          servidor MCP (stdio)
deploy/               instalação local
```

## Lado nativo

O Rust é pequeno de propósito: leitura e escrita presas à pasta do vault, um watcher que emite `vault:changed` com os caminhos que mudaram (em lotes de 120ms) e o protocolo `mocha://`. A lógica do vault mora no `@mocha/core`, que o MCP também usa, então app e agente leem e escrevem o mesmo formato.

## Isolamento dos blends

Cada versão de blend é servida numa origem própria (`mocha://v<n>.<slug em hex>/`), que só enxerga a pasta daquela versão. O iframe roda com `allow-scripts allow-same-origin` relativo a essa origem: carrega o próprio `tokens.css` e assets, mas o HTML que um agente escreve não lê o resto do vault nem alcança o app.

`mocha://localhost/` serve o vault inteiro para o próprio app (imagens do briefing, assets).

## Miniaturas congeladas

Capas e miniaturas pedem a tela com `?thumb`. Nesse caso o protocolo injeta no `<head>` um CSS que desliga animações e transições e um script que anula `requestAnimationFrame` e `setInterval` e pausa animações SVG e Web Animations no `load`. Sem isso, um blend animado (blur em movimento, SVG com `repeatCount="indefinite"`) faz o WebKit recompor todas as miniaturas a cada quadro e o app trava. O visor mostra a tela sem congelar.

## Visor pausável

No visor a tela anima só com o mouse em cima. O protocolo injeta nas telas sem `?thumb` um controle que recebe `pause` e `play` por `postMessage`: pausado, ele para as animações infinitas e as SVG, segura os `requestAnimationFrame` e pula os `setInterval`; animações curtas, como um fade-in, terminam normalmente. O `FramePreview` manda `play` quando o mouse entra no iframe e `pause` quando sai ou quando a tela recarrega. No WebKitGTK, cada quadro com `backdrop-filter` refaz o blur, então um blend animado parado na tela ocupava o compositor e travava o app.

## Atualização ao vivo

Um evento do watcher invalida as consultas da ideia tocada e soma um contador por pasta de versão. O contador entra na URL dos iframes (`?t=<n>`), que recarregam sozinhos. O editor recarrega o tópico aberto quando o arquivo muda e não há nada por salvar.

## Renderer do WebKitGTK

No Linux o app liga `WEBKIT_DISABLE_DMABUF_RENDERER=1` ao iniciar, a não ser que a variável já venha definida. Com o renderer DMABUF, duas ou mais telas paradas com várias camadas de `filter: blur` deixavam o compositor do WebKitGTK 2.54 recompondo sem parar (~120% de CPU numa GPU Intel), e as miniaturas da ideia nunca apareciam. Sem ele, as mesmas telas ficam em 0%.
