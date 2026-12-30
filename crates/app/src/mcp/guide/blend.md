Cada versao do blend (blends/vN/) e o design feito a partir do briefing, em tres camadas:
1. tokens.json: paleta (colors), fontes (fonts), raios (radii), espacos (spacing), sombras (shadows).
   tokens.css e GERADO a partir dele: nunca edite a mao; use definir_tokens.
2. componentes/<nome>.html: um arquivo por componente (botao, campo, caixa, alerta, modal, cabecalho, card...).
   componentes.css e GERADO juntando o CSS de todos: nunca edite a mao.
3. *.html: as telas, uma por arquivo (index.html primeiro). O <title> vira o nome da tela no app (ver Organizar).
- notas.md: o que mudou nesta versao; a primeira linha ("# v42 · Biblioteca") e o nome da versao no app.
  assets/: svgs, imagens e fontes da versao.

Componentes (obrigatorio: e o que deixa o design coerente):
- A tela so arruma; quem pinta e o componente. O <style> de uma tela so faz layout: display, grid, flex, gap,
  margin, padding, width/height, position, overflow, media queries. Cor, fundo, borda, raio, sombra, fonte,
  opacidade, transicao e animacao moram num componente.
- Um componente e um HTML com:
  <title>Botao</title> (o nome) e <meta name="description" content="..."> (para que serve, quando usar);
  <link rel="stylesheet" href="../tokens.css"> e <link rel="stylesheet" href="../componentes.css">;
  <style data-componente> com o CSS, so com var(--*) dos tokens, classes .nome, .nome__parte, .nome--variante;
  no <body>, cada variante e estado num <section data-variante="Primario">exemplo</section>. O app mostra o
  arquivo como vitrine, com o nome de cada secao.
- base.html e o componente da pagina: reset, body, titulos, texto e o color-scheme (dark ou light), que as barras
  de rolagem e os controles nativos seguem. Vem primeiro no componentes.css.
- Precisou de algo visual que nao existe? Crie ou estenda o componente antes, depois use na tela.
  Repetiu o mesmo arranjo de pecas em duas telas? Isso e uma parte (abaixo).
- verificar_blend lista o que foge disso: estilo visual ou cor solta na tela, classe que nenhum componente define,
  <button>/<input>/<select>/<textarea>/<dialog> sem classe de componente, tela sem link para componentes.css.
  escrever_arquivo_blend ja devolve os avisos do arquivo escrito. Termine sem avisos.
- Escreveu arquivos direto no disco, sem o MCP? Rode verificar_blend: ele regenera o componentes.css.
- Versao sem componentes/ e do jeito antigo e nao recebe avisos. Ao criar a proxima versao a partir dela,
  comece extraindo os componentes que as telas repetem.

Partes (markup que se repete entre telas: mapa, barra de status, cabecalho com a marca):
- partes/<nome>.html e um HTML como o de componente (<title>, <meta name="description">, links para ../tokens.css e
  ../componentes.css, <script src="../partes.js"></script> no <head>), com o trecho no <body>. Sem <style>: ele
  nao vai junto para a tela. O visual e o arranjo interno moram nos componentes; a parte so junta pecas.
- Na tela: <script src="partes.js"></script> no <head> e <mocha-parte nome="status" hora="07:19"></mocha-parte>
  onde a parte entra. Cada atributo preenche o {{hora}} da parte (como texto); o que vier dentro de <mocha-parte>
  entra no <slot></slot> dela. Uma parte pode usar outra.
- partes.js e GERADO (escrever_arquivo_blend e verificar_blend regeneram) e monta as partes quando a pagina
  carrega; cada elemento de cima da parte ganha data-parte="<nome>". O topo da parte e HTML: um <svg> inteiro
  serve, pedaco solto de SVG nao.
- verificar_blend avisa parte que nao existe, tela que usa parte sem carregar partes.js e <style> numa parte.

Icones:
- A biblioteca e decisao do projeto e fica em icons no tokens.json (prefixo do Iconify: mdi, lucide, tabler...).
  Se o projeto que vai implementar o design ja usa uma, use a mesma (MaterialCommunityIcons do @expo/vector-icons
  -> mdi, lucide-react -> lucide); senao pergunte ao usuario, que tambem escolhe na aba Icones do app.
  definir_tokens substitui o tokens.json inteiro: mande icons junto para nao perder a biblioteca.
- buscar_icone acha ids na biblioteca; adicionar_icone salva icones/<nome>.svg e cria var(--icon-<nome>) no
  tokens.css (um data URI). O nome e o papel no design (estrela, fechar, rotinas), nao o da biblioteca.
- Use num componente de icone, com a cor do componente:
  .icone { background: currentColor; mask: var(--g) center / contain no-repeat; }
  .icone--estrela { --g: var(--icon-estrela); }
  verificar_blend avisa var(--icon-*) que nao existe.

Ao montar ou editar um blend:
- Cada tela linka tokens.css e componentes.css e usa so var(--color-*), var(--font-*), var(--radius-*),
  var(--space-*), var(--shadow-*). O nome do token vira a variavel: color "on-primary" -> --color-on-primary.
- HTML sem build e sem framework: CSS em <style>, JS inline ou num .js da versao (guia "movimento").
- Pensado pra ser reimplementado por outro agente noutra stack.
- O app mostra cada tela em desktop (1440px), tablet (834px) e celular (390px). Ideia multiplataforma:
  a mesma tela responde a largura com media queries, em vez de um arquivo por dispositivo.
- Mudanca grande = versao nova (criar_blend copia a mais nova). Ajuste pequeno = editar a versao atual.
  Comecando do zero: criar_blend com a_partir_de 0 traz um kit generico de componentes; kit: false traz so a base.
- Escreva em notas.md o que mudou e por que.

Organizar as telas (cada versao copia as telas da anterior; o usuario acha a tela pela lista agrupada do app):
- O <title> e "Grupo · Opcao · Nome": "Biblioteca · A · Capas vazando", "Fila · Lista". O app agrupa pelo que vem
  antes do primeiro " · ". Um grupo por area do app, com o mesmo nome em todas as versoes.
- Opcoes para o usuario escolher: uma tela por opcao no mesmo grupo (A, B, C) e, em notas.md, o que cada uma ganha
  e custa.
- O usuario escolheu? organizar_telas marca a escolhida e descarta as outras opcoes (so as opcoes: telas do grupo que
  nao concorrem ficam). Ele tambem marca no app, e ler_blend mostra o estado. Descartada some da lista do app, sai do
  verificar_blend e nao vai para a proxima versao; o arquivo fica na versao dela.
- ler_blend devolve o mapa (telas por grupo, quais sao novas nesta versao, componentes e para que servem, partes)
  sem HTML. Peca em arquivos o HTML do que vai ler ou mexer, inclusive dos componentes que a tela vai usar: eles
  vem com as classes e variantes.

Conferir o que fez:
- ver_tela mostra a tela (ou componentes/<nome>.html, a vitrine, ou partes/<nome>.html) do jeito que o app mostra,
  na largura do dispositivo; uma lista de dispositivos olha em varios de uma vez. inteira: true pega a pagina toda.
- inspecionar_tela mede o que o olho estima: conteudo fora da tela ou rolagem lateral, texto cortado, bloco com
  conteudo espremido abaixo do que tem dentro (flex que encolheu um filho com overflow), textos e controles um por
  cima do outro, imagem e fonte que nao carregaram. Cada problema vem com seletor, texto e caixa em px. Sao candidatos:
  confira no print, uma sobreposicao de proposito (texto sobre imagem) fica.
- Depois de escrever uma tela, olhe nos dispositivos que importam para a ideia, corrija e olhe de novo.
