# Terminal

O binário novo, em Rust, abre a janela, responde no terminal e serve o MCP. Ainda não vem na instalação: rode do código com `just build` (o binário fica em `target/release/mocha`).

```sh
mocha                             # abre a janela
mocha abrir gruvi                 # abre a janela numa ideia
mocha listar                      # ideias, da mais recente para a mais antiga
mocha listar treino               # só as que têm o texto no nome ou no briefing
mocha ler gruvi                   # briefing, referências e versões
mocha verificar gruvi -v 48       # o que está fora do padrão; sai com 1 se achar algo
mocha print gruvi fila.html -d celular -o fila.png
mocha mcp                         # servidor MCP, pela entrada e saída padrão
```

A ideia pode ser o nome, um pedaço dele ou o nome da pasta. `--json` responde em JSON. O vault é o mesmo do app: `MOCHA_VAULT`, a pasta escolhida no app ou `~/Mocha`.

`print` precisa de um Chrome, Chromium, Brave ou Edge instalado; `MOCHA_CHROME` aponta outro executável.

Para ligar um agente ao MCP novo:

```sh
claude mcp add mocha -s user -- "$PWD/target/release/mocha" mcp
```
