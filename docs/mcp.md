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
| `ler_ideia` | briefing completo, referências visuais, versões e caminhos |
| `criar_ideia` | ideia nova |
| `escrever_topico` | cria ou substitui um tópico do briefing |
| `ler_blend` | telas (HTML), tokens, notas e arquivos de uma versão |
| `criar_blend` | próxima versão, copiando a mais nova (ou do zero) |
| `escrever_arquivo_blend` | tela, svg, css ou notas dentro de uma versão |
| `definir_tokens` | paleta, fontes, raios, espaços e sombras; regenera o `tokens.css` |

O parâmetro `ideia` aceita slug, nome ou um pedaço do nome: dá para mencionar a ideia no chat e o agente acha.

`ler_ideia` lista o caminho de cada imagem de `briefing/assets/` e pede ao agente que abra todas antes de desenhar. As regras de como montar um blend vão nas instruções do servidor, em `packages/mcp/src/index.ts`.
