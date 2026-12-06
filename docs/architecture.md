# Arquitetura

```
apps/desktop          Tauri 2 + React 19 + Vite + Tailwind 4
  src-tauri/          disco preso ao vault, watcher, protocolo mocha:// dos iframes
  src/editor/         CodeMirror 6 com live preview
  src/screens/        ideias, ideia (briefing e blends), escolha do vault
apps/extension        extensão do navegador e a ponte (native messaging) que escreve no vault
packages/core         formato do vault; usado pelo app, pelo MCP e pela ponte da extensão
packages/mcp          servidor MCP (stdio)
deploy/               instalação local
```

## Lado nativo

O Rust é pequeno de propósito: leitura e escrita presas à pasta do vault, um watcher que emite `vault:changed` com os caminhos que mudaram (em lotes de 120ms), o protocolo `mocha://` e um GET cru (`http_get`) para baixar referências da web, que a webview não busca em outra origem por causa do CORS. A lógica do vault mora no `@mocha/core`, que o MCP também usa, então app e agente leem e escrevem o mesmo formato. Que imagem buscar numa página (`og:image`, original do Pinterest) também fica no core: o app passa o `http_get`, o MCP e a ponte da extensão passam o `fetch` do Node.

## Arquivos gerados

`tokens.css` sai do `tokens.json` e `componentes.css` sai de `componentes/*.html`, pelo `@mocha/core`. O MCP e o app regeneram ao escrever; para quem escreve direto no disco, o app regenera quando o watcher vê `tokens.json` ou `componentes/` mudar, e o `verificar_blend` do MCP também. Só reescreve quando o conteúdo muda, e o gerado fica fora do padrão que dispara a regeneração, então não há laço.

A verificação de coerência (`checkScreen`, `checkComponent`) é texto puro no core, sem DOM: o mesmo resultado no app e no MCP.

## Isolamento dos blends

Cada versão de blend é servida numa origem própria (`mocha://v<n>.<slug em hex>/`), que só enxerga a pasta daquela versão. O iframe roda com `allow-scripts allow-same-origin` relativo a essa origem: carrega o próprio `tokens.css` e assets, mas o HTML que um agente escreve não lê o resto do vault nem alcança o app.

`mocha://localhost/` serve o vault inteiro para o próprio app (imagens do briefing, assets).

## Miniaturas congeladas

As miniaturas das telas no painel de blends pedem a tela com `?thumb`. Nesse caso o protocolo injeta no `<head>` um CSS que desliga animações e transições e um script que anula `requestAnimationFrame` e `setInterval` e pausa animações SVG e Web Animations no `load`. Sem isso, um blend animado (blur em movimento, SVG com `repeatCount="indefinite"`) faz o WebKit recompor todas as miniaturas a cada quadro e o app trava. O visor mostra a tela sem congelar.

## Capas da lista de ideias

A lista de ideias não roda HTML de blend: cada capa é um print da primeira tela da versão mais nova, pedido com `?capa`. O protocolo abre a tela numa janela escondida do próprio WebKit, na origem da versão e com `?thumb` (congelada), espera o load e mais 600 ms para as fontes da web, tira o print, reduz para 640×400 e guarda em JPEG de qualidade 60 (10 a 30 KB) em `~/.cache/app.mocha.desktop/capas`, uma por tela: quando a versão muda (`?v=` na URL), a capa antiga sai. Uma captura por vez, e o processo do WebKit da janela escondida é encerrado antes de fechá-la, senão ficava ~100 MB por captura até o app fechar.

O WebKitGTK só desenha numa janela realizada; realizar sem mostrar não põe nada na tela. Medido com 12 ideias, 9 delas com camadas de `filter: blur` e 300 cartões com `backdrop-filter`: com iframes, a página gastava 19 s de CPU para abrir a lista e chegava a 713 MB; com os prints, 1 s e 181 MB. Com telas simples a memória é a mesma dos dois jeitos. O print só existe no Linux; nos outros sistemas, e se a tela não abrir em 10 s, o cartão mostra o monograma.

## Miniaturas das referências

O WebKitGTK guarda cada imagem visível decodificada no tamanho original, por menor que ela apareça: uma foto de celular de 12 MP ocupa ~48 MB. Medido no `webkit2gtk-4.1`, um quadro com 12 dessas fotos na tela levava o processo da página de ~100 MB para ~710 MB; com miniaturas de 640px, para ~120 MB. Fora da tela o WebKit solta a imagem, então o custo é o das que estão visíveis.

Por isso os cartões do quadro pedem a imagem com `?thumb`, e o protocolo devolve uma cópia com até 640px de largura, girada conforme o EXIF. A cópia fica no cache do app (`~/.cache/app.mocha.desktop/miniaturas`), fora do vault, com o nome tirado do caminho, da data e do tamanho do arquivo, e vai com cache imutável: a URL leva a data do arquivo (`?v=`). Gerar decodifica a original, então são duas por vez; uma foto de 12 MP leva ~150 ms na build release, uma vez só. Imagem que já cabe, SVG e AVIF vão originais. O visor abre a original.

## Visor pausável

No visor a tela anima só com o mouse em cima. O protocolo injeta nas telas sem `?thumb` um controle que recebe `pause` e `play` por `postMessage`: pausado, ele para as animações infinitas e as SVG, segura os `requestAnimationFrame` e pula os `setInterval`; animações curtas, como um fade-in, terminam normalmente. O `FramePreview` manda `play` quando o mouse entra no iframe e `pause` quando sai ou quando a tela recarrega. No WebKitGTK, cada quadro com `backdrop-filter` refaz o blur, então um blend animado parado na tela ocupava o compositor e travava o app.

## Revisão por áreas

Junto do controle de pausa, o protocolo injeta nas telas do visor o `src-tauri/src/revisao.js` (o `pnpm dev:web` injeta o mesmo arquivo pelo Vite). O app não lê o documento do iframe, que tem origem própria; o script conversa por `postMessage` com a chave `revisao`: avisa a rolagem da tela, rola quando o app pede (roda do mouse no modo de revisão, ir a um comentário) e mede uma área, devolvendo-a em px do conteúdo com o seletor e o texto do menor elemento que a cobre e um resumo dos elementos dentro dela. Tela de app costuma rolar num painel, não na página: o script segue o maior painel rolável quando a página não rola, a roda rola o painel sob o ponteiro, e uma área fora do que rola (cabeçalho fixo, barra lateral) vai marcada como fixa, para o marcador não andar com a rolagem. O app só desenha por cima: uma camada na caixa do iframe, que converte a escala do modo encaixar. Nada do blend alcança o app; o pior que uma tela pode fazer é mandar uma medida errada.

## Atualização ao vivo

Um evento do watcher invalida as consultas da ideia tocada e soma um contador por pasta de versão. O contador entra na URL dos iframes (`?t=<n>`), que recarregam sozinhos. O editor recarrega o tópico aberto quando o arquivo muda e não há nada por salvar.

## Renderer do WebKitGTK

No Linux o app liga `WEBKIT_DISABLE_DMABUF_RENDERER=1` ao iniciar, a não ser que a variável já venha definida. Com o renderer DMABUF, duas ou mais telas paradas com várias camadas de `filter: blur` deixavam o compositor do WebKitGTK 2.54 recompondo sem parar (~120% de CPU numa GPU Intel), e as miniaturas da ideia nunca apareciam. Sem ele, as mesmas telas ficam em 0%.
