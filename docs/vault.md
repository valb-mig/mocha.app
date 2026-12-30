# O vault

Tudo que o mocha guarda é arquivo comum numa pasta, `~/Mocha` por padrão. O menu `⋯` → **Trocar pasta…** escolhe outra, e `MOCHA_VAULT` vale para o `pnpm dev:web` e para o MCP.

```
~/Mocha/
  ideias/<slug>/
    ideia.json                 nome, tipo (aplicação ou peça única), datas, ordem dos tópicos
    referencias/               quadro de referências: uma imagem por arquivo
      referencias.json         nota e link de origem de cada imagem
      Checkout/                uma pasta por contexto, com as imagens
        referencias.json       e as notas dela
    briefing/
      Visão geral.md           um arquivo por tópico; o título é o nome do arquivo
      assets/                  imagens coladas ou soltas no editor
    blends/
      v1/
        tokens.json            colors, fonts, radii, spacing, shadows, durations, easings e icons (a biblioteca)
        tokens.css             gerado do tokens.json e de icones/ (var(--color-*), var(--icon-*)…)
        icones/
          estrela.svg          um ícone por arquivo, baixado da biblioteca escolhida
        componentes/
          botao.html           um componente por arquivo: CSS e uma seção por variante
        componentes.css        gerado dos componentes
        partes/
          status.html          markup que se repete entre telas, com {{parâmetros}} e <slot>
        partes.js              gerado das partes; monta cada <mocha-parte> na tela
        interacao.js           gerado quando uma tela o carrega; liga modal, menu, abas e arrastar por data-*
        index.html             uma tela por .html; o <title> vira o nome da tela
        notas.md               o que mudou nesta versão; a 1ª linha é o nome da versão
        blend.json             data, versão de origem, grupo e estado das telas
        comentarios.json       comentários de revisão nas telas desta versão
        assets/                svgs, imagens, fontes
  .lixeira/                    nada é apagado de vez; vem para cá
```

Dá para editar tudo por fora (editor, agente, git): o app observa a pasta e atualiza na hora, inclusive os iframes das telas. Quando aparece uma versão nova, o visor passa para ela, a não ser que você tenha escolhido outra versão.

## Referências

O quadro mostra as imagens de `referencias/`, da mais nova para a mais antiga. Entram soltas ou coladas no app, por um link (de imagem ou de página, que traz a imagem de prévia), pela [extensão do navegador](extension.md) ou pelo `adicionar_referencia` do MCP. Imagem copiada para a pasta por fora também aparece.

O quadro se separa em pastas, uma por contexto (checkout, tipografia, concorrentes…), para o agente poder olhar só as imagens de uma delas. Cada pasta é uma pasta de verdade, `referencias/<nome>/`, com o nome como aparece no app (acento e espaço inclusos), as imagens e o `referencias.json` dela: mover ou renomear a pasta por fora leva as notas junto. Há um nível só; as imagens fora de pasta ficam na raiz. No app, as pastas aparecem como cartões no topo do quadro e abaixo de **Referências** na barra lateral; arrastar uma imagem até uma delas a move, e o clique direito tem **Mover para**. O que entra (solto, colado, por link) vai para a pasta aberta. Uma pasta na lixeira vai inteira para `.lixeira/`, com as imagens.

```json
{
  "pin.jpg": { "note": "o menu em pílulas", "link": "https://br.pinterest.com/pin/123/" }
}
```

`referencias.json` só guarda as imagens que têm nota ou link. O `ler_ideia` do MCP entrega ao agente o caminho de cada imagem com a nota e o link, agrupado por pasta, e o `ler_referencias` entrega uma pasta só. Ideias criadas antes do quadro guardavam as imagens da criação no tópico `Inspiração.md`, que continua um tópico comum.

## Aplicação ou peça única

Toda ideia é de um tipo, no `ideia.json` (`"kind"`). **Aplicação** (`app`, o padrão, e o que vale para ideias de antes do campo) tem telas que o visor mostra em desktop, tablet e celular. **Peça única** (`piece`) é uma peça só (logo, ícone, cartaz, ilustração): o entregável é um arquivo em `assets/`, como `logo.svg`, só formas e sem fonte, e as telas viram pranchas de 1440 × 900 que apresentam a peça (a principal, construção, variações, aplicações). Na peça, o visor chama as telas de Pranchas e não mostra o seletor de dispositivo. Uma versão de peça criada do zero vem com a base, o componente Prancha, uma peça de exemplo em `assets/peca.svg` e a prancha principal.

O tipo se escolhe ao criar a ideia, no app ou pelo `criar_ideia` do MCP.

## Componentes

Um blend tem três camadas: **tokens → componentes → telas**. A tela só arruma; quem pinta é o componente. Assim o mesmo botão, a mesma caixa e o mesmo alerta aparecem iguais em todas as telas, e uma mudança num componente vale para o blend inteiro.

Cada componente é um `componentes/<nome>.html`:

```html
<title>Botão</title>
<meta name="description" content="Ação. Um primário por área; fantasma para ações discretas.">
<link rel="stylesheet" href="../tokens.css">
<link rel="stylesheet" href="../componentes.css">
<style data-componente>
  .botao { … }            /* só var(--*) dos tokens */
  .botao--primario { … }
</style>
…
<section data-variante="Primário"><button class="botao botao--primario">Salvar</button></section>
<section data-variante="Desabilitado"><button class="botao botao--primario" disabled>Salvar</button></section>
```

O `componentes.css` junta o `<style data-componente>` de todos (a `base.html`, com reset, corpo, títulos e o `color-scheme` que as barras de rolagem e os controles nativos seguem, vem primeiro) e traz as regras da vitrine: aberto no app, na aba **Componentes** do visor, ou direto num navegador, cada `<section data-variante>` aparece como um bloco com o nome em cima. Nunca se edita a mão: o mocha regenera quando um componente muda, inclusive quando um agente escreve direto no disco com o app aberto.

Uma versão criada do zero já vem com um kit (base, botão, campo, caixa, alerta e modal) e uma tela que usa só ele.

### O que conta como fugir da regra

O verificador aponta, no visor (ao lado do seletor de dispositivo) e nas respostas do MCP:

- propriedade visual no `<style>` ou no `style=""` de uma tela: cor, fundo, borda, raio, sombra, fonte, opacidade, transição, animação. Layout (grid, flex, gap, margem, tamanho, posição) pode;
- cor solta (`#hex`, `rgb()`, `oklch()`…) numa tela ou num componente, em vez de `var(--color-*)`;
- classe que nem um componente nem o layout da própria tela define;
- `<button>`, `<input>`, `<select>`, `<textarea>` ou `<dialog>` sem classe de componente;
- tela que não linka `componentes.css`, componente sem CSS ou sem variante, base sem `color-scheme`;
- `<mocha-parte>` de uma parte que não existe, tela que usa parte sem carregar `partes.js`, `<style>` numa parte;
- `var(--icon-*)` de um ícone que não está em `icones/`.

É aviso, não bloqueio. Versão sem `componentes/` é do jeito antigo e não recebe avisos.

## Partes

Componente pinta uma peça; parte junta peças que se repetem entre telas, como o mapa, a barra de status ou o cabeçalho com a marca. Cada parte é um `partes/<nome>.html` montado como um componente (`<title>`, `<meta name="description">`, links para `../tokens.css` e `../componentes.css`, `<script src="../partes.js">`), com o trecho no `<body>` e sem `<style>`: o visual e o arranjo interno moram nos componentes.

A tela carrega `partes.js` e põe a parte onde ela entra:

```html
<script src="partes.js"></script>
...
<mocha-parte nome="status" hora="07:19"><span class="icone icone--sino"></span></mocha-parte>
```

Cada atributo preenche o `{{hora}}` da parte, como texto, e o que vier dentro de `<mocha-parte>` entra no `<slot></slot>` dela. Uma parte pode usar outra. O `partes.js` é gerado a partir de `partes/` (com o conteúdo embutido, então a tela abre direto no navegador, sem servidor) e monta as partes quando a página carrega; cada elemento de cima da parte ganha `data-parte="<nome>"`. O topo de uma parte é HTML: um `<svg>` inteiro serve, um pedaço solto de SVG não. As partes aparecem na aba **Componentes**, depois dos componentes.

## Ícones

A biblioteca de ícones é escolha do projeto e fica em `icons` no `tokens.json`, como prefixo do [Iconify](https://icon-sets.iconify.design/) (`mdi`, `lucide`, `tabler`…). Quando o projeto que vai implementar o design já usa uma biblioteca, o blend usa a mesma: `MaterialCommunityIcons` do `@expo/vector-icons` é `mdi`, `lucide-react` é `lucide`. Na aba **Ícones** do visor dá para escolher a biblioteca e ver os ícones da versão.

O agente procura com `buscar_icone` e guarda com `adicionar_icone`: o SVG vai para `icones/<nome>.svg`, com o nome do papel no design (`estrela`, `fechar`), e o `tokens.css` ganha `--icon-<nome>` como data URI. Um componente de ícone usa a variável como máscara e pinta com a própria cor:

```css
.icone { background: currentColor; mask: var(--g) center / contain no-repeat; }
.icone--estrela { --g: var(--icon-estrela); }
```

Trocar de biblioteca não converte os ícones já guardados: o agente busca cada um de novo na biblioteca nova.

## Telas

Cada `.html` da versão é uma tela, montada com os componentes (`<link rel="stylesheet" href="tokens.css">` e `<link rel="stylesheet" href="componentes.css">`). O visor mostra a tela em desktop (1440px), tablet (834px) ou celular (390px); uma ideia multiplataforma usa media queries na mesma tela em vez de um arquivo por dispositivo.

Cada versão copia as telas da anterior, então a lista cresce. O visor organiza assim:

- **Grupo**: o `<title>` segue `Grupo · Opção · Nome` (`Biblioteca · A · Capas vazando`), e a tela entra no grupo do que vem antes do primeiro ` · `. Grupo com uma tela só aparece solto, no fim.
- **Novas nesta versão**: telas criadas ou mudadas depois que a versão foi criada (o arquivo é mais novo que o `createdAt` do `blend.json`). Aparecem no topo, com um ponto.
- **Escolhida e descartada**: pelo menu da tela (ou clique direito), ou pelo `organizar_telas` do MCP. Descartada some da lista e do painel, sai dos avisos de coerência e não vai para a próxima versão; o arquivo continua na versão dela.
- **Busca**: `Ctrl K` ou `/` abre a lista com o campo de busca; setas escolhem e `Enter` abre.
- **Versões**: o seletor mostra cada versão com o nome tirado da primeira linha do `notas.md` (`# v41 · Biblioteca`).

```json
{
  "createdAt": "2026-12-16T14:32:32.007Z",
  "basedOn": 40,
  "screens": {
    "biblioteca-b.html": { "status": "chosen" },
    "biblioteca-a.html": { "status": "discarded" },
    "fila-lista.html": { "group": "Fila" }
  }
}
```

O app guarda o texto lido de cada arquivo junto da data e do tamanho dele e só relê o que mudou. Mudou uma tela, só o iframe dela recarrega; tokens, componentes, partes e assets recarregam todas. As miniaturas do painel de blends são prints (`?capa`), como as capas da lista de ideias.

## Comentários de revisão

No visor, **Revisar** liga o modo de revisão: arrasta-se um retângulo sobre a tela, escreve-se o que corrigir, e o comentário fica numerado em cima da área. A lista ao lado tem todos os da versão; clicar num leva à tela, ao dispositivo e à posição dele. Dá para resolver, reabrir e excluir.

Os comentários ficam em `comentarios.json` na pasta da versão, porque falam daquelas telas: uma versão nova não herda os da anterior. Cada um guarda:

```json
{
  "id": "c1abc2de",
  "screen": "index.html",
  "device": "desktop",
  "area": { "x": 120, "y": 640, "width": 380, "height": 96 },
  "text": "Botão grande demais, alinhar com o campo",
  "target": {
    "selector": "main.painel > form.busca",
    "text": "Buscar ideias Buscar",
    "elements": [{ "tag": "button", "classes": ["botao", "botao--primario"], "text": "Buscar" }]
  },
  "createdAt": "2026-12-06T14:03:11.000Z",
  "resolvedAt": "2026-12-06T14:20:40.000Z",
  "answer": "Botão passou para a variante pequena, alinhado ao campo"
}
```

A área é em px do conteúdo que rola (a página ou, numa tela de app com painéis, o maior painel rolável), na largura do dispositivo em que foi marcada; com `"fixed": true` ela está num pedaço que não rola, como um cabeçalho fixo ou uma barra lateral, e vale em px da janela. `target` é o que estava sob a área: o menor elemento que a cobre quase toda (seletor e texto, para saber qual dos cartões iguais é) e, dentro dele, os componentes e elementos com sentido (botão, título, imagem…) que caem na área. O agente lê com `ler_comentarios` e responde com `resolver_comentario` (ver `docs/mcp.md`).
