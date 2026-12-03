<div align="center">

<img src="apps/desktop/app-icon.svg" width="96" alt="Logo do mocha: uma xícara de café com leite num quadrado arredondado escuro">

# mocha

[![CI](https://github.com/valb-mig/mocha.app/actions/workflows/ci.yml/badge.svg)](https://github.com/valb-mig/mocha.app/actions/workflows/ci.yml)

</div>

Organizador de design de aplicações web, por ideia, para quem desenha com agentes de IA: o briefing, as imagens de referência e cada versão do design ficam juntos, e o agente lê e escreve tudo pelo MCP. Roda na máquina, sem login, e tudo é arquivo de verdade numa pasta (o *vault*).

![Uma ideia aberta no mocha: tópicos do briefing à esquerda, o texto com o esboço no meio e as versões do blend à direita](docs/images/ideia.png)

- **Ideia**: um projeto. Tem um briefing e os blends.
- **Briefing**: tópicos em markdown, estilo Obsidian, com imagens de referência coladas direto no editor. As imagens soltas ao criar a ideia vão para o tópico **Inspiração**.
- **Blend**: o design feito a partir do briefing, em HTML puro, versionado (`v1`, `v2`…). Cada versão tem telas, paleta, fontes, tokens, assets e notas, e cada tela abre em desktop, tablet ou celular.
- **MCP**: agentes leem o briefing, criam e editam blends e aplicam o design em outros projetos.

## Telas

**Ideias.** Cada ideia vira um cartão com a primeira tela do blend mais novo, quantos tópicos tem o briefing e a versão atual.

![Lista de ideias, cada uma com a prévia da primeira tela do blend](docs/images/ideias.png)

**Blend ao lado do briefing.** As telas da versão rodam ali mesmo e mudam na hora quando um agente ou um editor mexe no HTML.

![Briefing da ideia à esquerda e, à direita, a tela Canteiros do blend v2 rodando](docs/images/blend.png)

**Paleta e fontes**, lidas do `tokens.json` da versão.

| Paleta | Fontes |
| --- | --- |
| <img src="docs/images/paleta.png" alt="Aba Paleta: as cores do blend agrupadas em base, texto, acento e natureza, com o hex de cada uma"> | <img src="docs/images/fontes.png" alt="Aba Fontes: título, corpo e mono com família, fallback, pesos e uma frase de amostra"> |

## Instalar

```bash
deploy/install.sh
```

Compila a versão release e instala em `~/.local`: o binário em `bin/mocha`, o servidor MCP em `lib/mocha/mcp/`, o ícone e o `mocha.desktop`, para o mocha aparecer no lançador e poder ser fixado no dock. Rode de novo para atualizar.

Para ligar um agente, o menu `⋯` → **Conectar agente** mostra o comando com o caminho da instalação.

## Desenvolvimento

```bash
pnpm install
pnpm dev          # app Tauri
pnpm dev:web      # só a interface, no navegador, lendo o vault pelo servidor do Vite
pnpm check        # tipos
pnpm test         # testes do lado nativo
pnpm build        # binário release, sem pacote
```

`pnpm dev:web` usa o mesmo vault do app (`MOCHA_VAULT` troca a pasta).

## Docs

- [O vault](docs/vault.md): pastas, arquivos e telas
- [MCP](docs/mcp.md): conexão e ferramentas
- [Arquitetura](docs/architecture.md): lado nativo, isolamento dos blends e atualização ao vivo

## Licença

[MIT](LICENSE)
