# mocha

App desktop (Tauri 2 + React 19) que organiza o design de aplicações web por ideia, com um servidor MCP para agentes. Tudo é arquivo no vault (`docs/vault.md`).

Em migração para Rust e GPUI (ADR-008): `crates/` é o novo, `packages/` e `apps/` são o que o usuário ainda usa. Até a troca, uma regra nova do formato entra nos dois.

## Comandos

- `just check`, `just test`, `just build`: o workspace Rust. `just dev listar` roda o terminal, `just dev mcp` o servidor MCP, `just dev` a janela. Teste com `MOCHA_VAULT` apontando para uma cópia, nunca para o vault de verdade.

- `pnpm dev`: app Tauri. `pnpm dev:web`: só a interface no navegador, lendo o vault pelo Vite.
- `pnpm check`, `pnpm test`, `pnpm build`: o mesmo que o CI roda.
- `deploy/install.sh`: instala a release em `~/.local`. A versão instalada é a que o usuário usa no dia a dia.
- Release no GitHub: tag `vX.Y.Z` igual ao `version` do `tauri.conf.json` dispara `.github/workflows/release.yml` (`.deb`, `.rpm`, AppImage e extensão).

## Onde fica cada coisa

- `crates/core`: formato do vault e casos de uso, sem disco nem rede (ADR-009). `crates/infra`: disco, web, Chrome e o protocolo MCP; o que muda entre sistemas fica em `os/`. `crates/app`: a janela em GPUI (`window/`), o terminal (`cli/`) e as ferramentas do MCP (`mcp/`). As regras que o agente lê estão em `crates/app/src/mcp/guide/*.md` e os esquemas em `tools.json`.

- `packages/core`: formato do vault (`Vault`, caminhos, tokens, modelo de blend). Sem React nem Tauri; o app usa pelo `backend.fs` e o MCP pelo `nodeFs`.
- `packages/mcp`: ferramentas e instruções que o agente lê. Mudou o formato do vault ou o jeito de montar um blend, mude o `src/guide.ts` junto: `brief` são as instruções do servidor (o cliente corta acima de uns 4 KB, então só o essencial) e `TOPICS` o resto, que o agente lê pela ferramenta `guia`. `ver_tela` e `inspecionar_tela` usam o Chrome do sistema por CDP (`src/chrome.ts`).
- `apps/desktop/src-tauri`: só disco preso ao vault, watcher, protocolo `mocha://` (com miniaturas das referências e prints das capas) e um GET cru para referências. Lógica nova vai para o `core`, não para o Rust.
- `apps/desktop/src`: interface. `lib/` para estado e adaptadores, `components/` para peças reusáveis, `screens/` para telas.
- `apps/extension`: extensão do navegador (Chrome e afins, Zen) e o host de native messaging que escreve no vault pelo `core` (`docs/extension.md`).

## Regras

- Interface em pt-BR, tema escuro só, componentes de `@base-ui/react` com Tailwind.
- Blend roda em iframe com origem própria por versão; nada dele pode alcançar o app (`docs/architecture.md`).
- Blend em três camadas: tokens → componentes → telas. Tela só faz layout; o visual mora em `componentes/` (`docs/vault.md`).
- No `pnpm dev` as imagens do briefing não carregam (a página vem de `http://localhost:1420`); teste imagens na build release.
