# O vault

Tudo que o mocha guarda é arquivo comum numa pasta, `~/Mocha` por padrão. O menu `⋯` → **Trocar pasta…** escolhe outra, e `MOCHA_VAULT` vale para o `pnpm dev:web` e para o MCP.

```
~/Mocha/
  ideias/<slug>/
    ideia.json                 nome, datas, ordem dos tópicos
    briefing/
      Visão geral.md           um arquivo por tópico; o título é o nome do arquivo
      Inspiração.md            imagens soltas ao criar a ideia
      assets/                  imagens coladas ou soltas no editor
    blends/
      v1/
        index.html             uma tela por .html; o <title> vira o nome da tela
        tokens.json            colors, fonts, radii, spacing, shadows
        tokens.css             gerado do tokens.json (var(--color-*), var(--font-*)…)
        notas.md               o que mudou nesta versão
        blend.json             data e versão de origem
        assets/                svgs, imagens, fontes
  .lixeira/                    nada é apagado de vez; vem para cá
```

Dá para editar tudo por fora (editor, agente, git): o app observa a pasta e atualiza na hora, inclusive os iframes das telas. Quando aparece uma versão nova, o visor passa para ela, a não ser que você tenha escolhido outra versão.

## Telas

Cada `.html` da versão é uma tela, desenhada com os tokens (`<link rel="stylesheet" href="tokens.css">`). O visor mostra a tela em desktop (1440px), tablet (834px) ou celular (390px); uma ideia multiplataforma usa media queries na mesma tela em vez de um arquivo por dispositivo.
