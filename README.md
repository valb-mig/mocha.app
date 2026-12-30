<div align="center">

<img src="apps/desktop/app-icon.svg" width="96" alt="Logo do mocha: uma xícara de café com leite num quadrado arredondado escuro">

# mocha

[![CI](https://github.com/valb-mig/mocha.app/actions/workflows/ci.yml/badge.svg)](https://github.com/valb-mig/mocha.app/actions/workflows/ci.yml)

</div>

Organizador de design de aplicações web, por ideia, para quem desenha com agentes de IA: o briefing, as imagens de referência e cada versão do design ficam juntos, e o agente lê e escreve tudo pelo MCP. Roda na máquina, sem login, e tudo é arquivo de verdade numa pasta (o *vault*).

![Uma ideia aberta no mocha: tópicos do briefing à esquerda, o texto com o esboço no meio e as versões do blend à direita](docs/images/ideia.png)

- **Ideia**: um projeto. Tem referências, um briefing e os blends. É uma aplicação (telas) ou uma peça única (logo, ícone, cartaz, apresentada em pranchas).
- **Referências**: um quadro de imagens no estilo Pinterest, com nota e link de origem em cada uma, separado em pastas por contexto (que no disco são pastas de verdade, e o agente pode olhar uma só). Solte ou cole imagens e links (um pin vem no tamanho original), ou mande do navegador pela [extensão](docs/extension.md); as imagens soltas ao criar a ideia também vão para lá.
- **Briefing**: tópicos em markdown, estilo Obsidian, com imagens coladas direto no editor.
- **Blend**: o design feito a partir do briefing, em HTML puro, versionado (`v1`, `v2`…), em três camadas: tokens, componentes (botão, campo, caixa, alerta, modal…) e telas que só arrumam os componentes. Partes guardam o markup que se repete entre telas, e os ícones vêm da biblioteca que o projeto usa (Material Design Icons, Lucide, Tabler…). Cada versão tem também assets e notas, e cada tela abre em desktop, tablet ou celular.
- **Revisão**: marque uma área da tela e escreva o que corrigir. O comentário guarda a área e o que está sob ela, e o agente lê pelo MCP, corrige e responde.
- **MCP**: agentes leem o briefing, criam e editam blends, veem e medem as telas que escreveram e aplicam o design em outros projetos.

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

Cada versão tem `.deb`, `.rpm` e AppImage na página de [Releases](https://github.com/valb-mig/mocha.app/releases), com o servidor MCP dentro, e a extensão do navegador em `.zip` e `.xpi`. Do código:

```bash
deploy/install.sh
```

Compila a versão release e instala em `~/.local`: o binário em `bin/mocha`, o servidor MCP em `lib/mocha/mcp/`, o ícone e o `mocha.desktop`, para o mocha aparecer no lançador e poder ser fixado no dock. Também compila a extensão do navegador e registra a ponte dela; para carregar a extensão, veja [Extensão do navegador](docs/extension.md). Rode de novo para atualizar.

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

Para soltar uma versão, suba o `version` do `apps/desktop/src-tauri/tauri.conf.json` (é o que vai nos pacotes), commite e empurre uma tag igual: `git tag v0.2.0 && git push origin v0.2.0`. O workflow `release.yml` confere a versão, roda os testes, empacota e publica a release com as notas tiradas dos commits desde a tag anterior. Tag com sufixo (`v0.2.0-beta.1`) sai como pre-release.

## Docs

- [O vault](docs/vault.md): pastas, arquivos e telas
- [MCP](docs/mcp.md): conexão e ferramentas
- [Terminal](docs/cli.md): `mocha listar`, `verificar`, `print` e o MCP em Rust
- [Extensão do navegador](docs/extension.md): mandar imagens do Pinterest e de outros sites para o quadro
- [Arquitetura](docs/architecture.md): lado nativo, isolamento dos blends e atualização ao vivo

## Licença

[MIT](LICENSE)
