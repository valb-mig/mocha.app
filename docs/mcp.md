# MCP

O servidor fica em `packages/mcp` e vai junto na instalação, em `~/.local/lib/mocha/mcp/mocha-mcp.js`. No app, o menu `⋯` → **Conectar agente** mostra o comando com o caminho certo.

Rodando do código:

```bash
pnpm --filter @mocha/mcp build
claude mcp add mocha -s user -- node "$(pwd)/packages/mcp/dist/mocha-mcp.js"
```

O vault que o MCP usa: `MOCHA_VAULT` > pasta escolhida no app > `~/Mocha`.

## Ferramentas

| Ferramenta | |
| --- | --- |
| `buscar_ideia` | acha a ideia pelo nome, título de tópico ou texto do briefing |
| `listar_ideias` | todas, da mais recente para a mais antiga |
| `ler_ideia` | briefing completo, referências visuais, versões (com o nome e quantas telas novas) e caminhos |
| `criar_ideia` | ideia nova, aplicação ou peça única (logo, ícone, cartaz) |
| `escrever_topico` | cria ou substitui um tópico do briefing |
| `adicionar_referencia` | junta ao quadro uma imagem da web, por link da imagem ou da página, numa pasta se quiser |
| `ler_referencias` | as pastas do quadro com quantas imagens cada uma tem, ou as imagens de uma pasta só |
| `mover_referencia` | leva uma imagem, com nota e link, para outra pasta (criada se faltar) |
| `ler_blend` | mapa de uma versão: telas por grupo (estado e quais são novas), componentes, partes, tokens, notas e avisos; HTML só dos `arquivos` pedidos (ou de tudo com `incluir_html`) |
| `criar_blend` | próxima versão, copiando a mais nova menos as telas descartadas (ou do zero, com o kit de componentes ou só com a base) |
| `organizar_telas` | grupo e estado (escolhida, descartada, aberta) das telas de uma versão |
| `escrever_arquivo_blend` | tela, componente, svg ou notas dentro de uma versão; devolve os avisos de coerência do arquivo |
| `verificar_blend` | regenera o `componentes.css` e lista os componentes e o que foge de "tela arruma, componente pinta" |
| `definir_tokens` | paleta, fontes, raios, espaços, sombras e a biblioteca de ícones; regenera o `tokens.css` |
| `buscar_icone` | procura ícones na biblioteca da versão, pelo Iconify |
| `adicionar_icone` | baixa um ícone para `icones/` e cria `var(--icon-<nome>)` no `tokens.css` |
| `ler_comentarios` | comentários de revisão de uma versão: tela, dispositivo, área e o que há sob ela |
| `resolver_comentario` | marca um comentário como resolvido, com uma resposta curta do que mudou |
| `guia` | as regras de um assunto: `blend`, `peca`, `comentarios` ou `referencias` |
| `ver_tela` | print PNG de uma tela, da vitrine de um componente ou de uma parte, em um ou mais dispositivos (desktop, tablet, mobile), só a primeira dobra ou a página inteira |
| `ver_animacao` | tira de quadros com o tempo de cada um, da entrada da tela ou do que um gesto provoca, e a lista das animações com avisos do que pesa (só no MCP em Rust) |
| `usar_tela` | clica, passa o mouse, arrasta, digita, aperta tecla e rola, com um print por passo e os erros de JS da página (só no MCP em Rust) |
| `gerar_icone_app` | de um SVG quadrado, grava `assets/icone/` com PNG de 16 a 512, `.ico` e, com um símbolo de uma cor, `black.svg` e `white.svg` (só no MCP em Rust) |
| `inspecionar_tela` | mede a tela em um ou mais dispositivos e lista rolagem lateral, conteúdo fora da tela, bloco espremido, texto cortado, sobreposição, imagem ou fonte que não carregou |

O parâmetro `ideia` aceita slug, nome ou um pedaço do nome: dá para mencionar a ideia no chat e o agente acha.

`ler_ideia` lista o caminho de cada imagem do quadro de referências (com nota e link), agrupado por pasta, e de `briefing/assets/`. Sem pastas, o agente abre todas antes de desenhar; com pastas, cada uma é um contexto, e ele olha as que tocam no que vai desenhar. Se você apontar uma pasta ("usa as referências de Checkout"), ele usa só ela, pelo `ler_referencias`. O nome da pasta aceita variação de caixa e acento. Com `adicionar_referencia`, o agente que pesquisa referências na web as deixa no quadro: de uma página vem a imagem de prévia (`og:image`), e um pin do Pinterest vem no tamanho original. As regras de como montar um blend ficam em `packages/mcp/src/guide.ts`: as instruções do servidor levam só o essencial, porque o cliente corta o que passa de uns 4 KB, e o resto o agente lê pela ferramenta `guia`, por assunto.

`ver_tela` e `inspecionar_tela` abrem a tela num Chrome sem janela, na largura do dispositivo e sem emulação de celular, como o iframe do app. Precisam de um Chrome, Chromium, Brave ou Edge instalado; o MCP procura no `PATH` e aceita o caminho em `MOCHA_CHROME`. O navegador abre na primeira chamada, é reaproveitado e fecha depois de dois minutos parado.

`buscar_icone` e `adicionar_icone` falam com a API pública do Iconify (`api.iconify.design`), então precisam de internet; o que só manda é o termo buscado e o nome do ícone. Depois de guardado em `icones/`, o ícone funciona sem rede. Sem biblioteca na versão, `buscar_icone` responde com as conhecidas e quais pacotes de cada uma o projeto pode estar usando.

Os comentários de revisão (`docs/vault.md`) são o jeito de mandar correção para o agente apontando o lugar: `ler_ideia` e `ler_blend` dizem quantos estão abertos, `ler_comentarios` devolve cada um com a tela, a largura do dispositivo, a área em px e o seletor e os elementos sob ela. As instruções pedem que o agente leia os abertos antes de mexer no blend e responda cada um com `resolver_comentario` na versão comentada, dizendo o que mudou (e em qual versão, quando a correção vira versão nova, que não leva os comentários); a resposta aparece na lista do visor.
