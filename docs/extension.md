# Extensão do navegador

Manda imagens do Pinterest (ou de qualquer site) para o quadro de referências de uma ideia, sem baixar e soltar no app. Fica em `apps/extension`.

- **Botão da extensão**: mostra as imagens da página (a de prévia primeiro, depois as que estão na tela). Escolha a ideia e, se ela tiver pastas no quadro, a pasta (a extensão lembra a última de cada ideia); marque as imagens, escreva uma nota se quiser e envie. A página vira o link de origem de cada uma.
- **Clique direito** → **Enviar ao mocha** → ideia: numa imagem, envia a imagem; num link ou na página, a imagem de prévia dela. Ideia com pastas vira submenu: **Fora de pasta** ou uma das pastas.

Pin do Pinterest chega no tamanho original, não na miniatura do feed. Imagem que já está no quadro não entra de novo.

## Como funciona

A extensão não fala com o app: ela fala com uma ponte, que o navegador roda por *native messaging* a cada envio e que escreve direto no vault, como o MCP. O binário `mocha` em Rust é a ponte quando um navegador o chama; o instalador atual ainda põe o script Node. Por isso funciona com o app fechado, e o app aberto mostra a imagem nova na hora, pelo watcher.

Só a extensão do mocha pode chamar a ponte: o manifesto dela lista o ID da extensão (no Chrome, fixado pela `key` do `manifest.json`; no Firefox e no Zen, `extension@mocha.app`).

## Instalar

`deploy/install.sh` compila a extensão e registra a ponte nos navegadores que encontrar (Chrome, Chromium, Brave, Vivaldi, Edge, Firefox e Zen). Precisa de `node` no `PATH`. Depois, carregue a extensão:

**Chrome, Brave, Vivaldi, Edge, Chromium**: `chrome://extensions` → ligue **Modo do desenvolvedor** → **Carregar sem compactação** → escolha `~/.local/share/mocha/extension`.

**Zen**: em `about:config`, ponha `xpinstall.signatures.required` em `false`. Depois `about:addons` → engrenagem → **Instalar extensão de arquivo…** → `~/.local/share/mocha/mocha.xpi`.

**Firefox**: o Firefox comum só instala extensão assinada pela Mozilla. Dá para testar em `about:debugging` → **Este Firefox** → **Carregar extensão temporária…** → `mocha.xpi`, mas ela some ao fechar o navegador.

Ao atualizar o mocha, rode o instalador de novo e recarregue a extensão (no Zen, instale o `.xpi` outra vez).

Se o popup disser que não achou o mocha, a ponte não está registrada para aquele navegador: rode o instalador e reinicie o navegador.
