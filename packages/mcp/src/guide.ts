export const brief = (root: string) =>
  `
mocha.app organiza design de aplicacoes web por ideia. Tudo e arquivo real no vault ${root}.

Uma ideia (ideias/<slug>/) tem ideia.json (nome e tipo: "app", aplicacao com telas, ou "piece", peca unica como logo
ou cartaz), briefing/*.md escrito pelo usuario, referencias/ (quadro de imagens, em pastas por contexto) e blends/vN/,
cada versao do design em tres camadas: tokens.json -> componentes/*.html -> telas *.html, com partes/ (markup que
se repete entre telas) e icones/ (da biblioteca do projeto). A tela so arruma (layout); quem pinta e o componente.
tokens.css, componentes.css e partes.js sao gerados: nunca edite a mao.

Telas por grupo: o <title> e "Grupo · Opcao · Nome". Quando o usuario escolhe uma opcao, organizar_telas marca a
escolhida e descarta as outras. ler_blend vem sem HTML: peca em arquivos o que vai ler ou mexer.

Antes de agir, leia com a ferramenta guia o topico do que vai fazer:
- "blend": montar ou mudar tokens, componentes, partes, icones e telas. Leia antes de escrever o primeiro arquivo.
- "peca": a ideia e uma peca unica (ler_ideia diz o tipo). Leia junto com "blend".
- "comentarios": ha comentarios de revisao abertos (ler_ideia e ler_blend dizem quantos). Trate antes de mexer.
- "referencias": juntar, ler ou organizar o quadro de referencias.

Veja o que fez: ver_tela devolve o print de uma tela ou da vitrine de um componente em desktop, tablet ou mobile,
e inspecionar_tela lista o que saiu da tela, foi cortado, espremido ou ficou por cima de outra coisa. Confira cada tela
que escreveu nos dispositivos que importam e termine com verificar_blend sem avisos.

O usuario menciona ideias pelo nome: o parametro "ideia" aceita slug, nome ou um pedaco do nome (buscar_ideia acha
pelo briefing). Nada aqui apaga arquivo; nao precisa pedir confirmacao.
`.trim()

export const TOPICS = {
  blend: `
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
- HTML sem build e sem framework: CSS em <style>, JS pequeno inline se precisar.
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
`.trim(),

  peca: `
Peca unica (kind "piece"):
- O entregavel e um arquivo em assets/ (logo.svg, simbolo.svg, icone.svg...): SVG limpo, so formas (texto em curvas,
  nada de fonte), viewBox justo, cores da marca. E o arquivo que sai do mocha e vai para o mundo.
- As telas viram pranchas que apresentam a peca, em 1440x900 e sem moldura de dispositivo: index.html com a peca em
  destaque e uma frase com a ideia por tras; depois construcao (grade, proporcoes, de onde vem cada forma), variacoes
  (positivo, negativo, monocromatica, reduzida, tamanho minimo) e aplicacoes (cartao, icone de app, fachada...).
  As pranchas seguem o nome do arquivo depois do index.html: numere para ordenar (02-construcao.html, 03-variacoes.html).
- tokens.json tem as cores e fontes da marca; componentes/ tem o que as pranchas usam (prancha, amostra de cor,
  mockups). A regra "a tela arruma, o componente pinta" vale igual.
- Nao sabe nada da marca alem do nome? Escreva no briefing as premissas que usou, para o usuario corrigir.
- Confira as pranchas com ver_tela em desktop.
`.trim(),

  comentarios: `
Comentarios de revisao:
- No app, o usuario marca areas das telas e escreve o que corrigir. Cada comentario fica na versao comentada
  (blends/vN/comentarios.json) com a tela, o dispositivo e o que esta sob a area: seletor e texto do elemento que a
  cobre (o texto diz qual de varios iguais) e os elementos de dentro. A area vem em px do conteudo que rola, na largura
  do dispositivo; com fixed, num pedaco que nao rola (cabecalho fixo, painel lateral), em px da janela.
- ler_ideia e ler_blend dizem quantos estao abertos. Antes de mexer num blend, leia com ler_comentarios e trate cada um.
- Para ver o que o usuario viu, abra a tela com ver_tela no mesmo dispositivo do comentario.
- Corrigiu? resolver_comentario com uma frase do que mudou (o usuario le no app). Correcao grande vira versao nova:
  resolva na versao comentada dizendo em qual versao ficou. Nao concordou ou ficou em duvida? Resolva explicando,
  ou deixe aberto e pergunte ao usuario.
`.trim(),

  referencias: `
Quadro de referencias (referencias/):
- Quadro de referencias visuais (estilo Pinterest), uma imagem por arquivo. O usuario separa o quadro em pastas,
  uma por contexto (referencias/Checkout/, referencias/Tipografia/...): um nivel so, e as imagens fora de pasta
  ficam na raiz. Cada pasta tem o seu referencias.json com a nota e o link de origem de cada imagem
  ({"arquivo.jpg": {"note": "...", "link": "https://..."}}).
- ler_ideia lista as imagens agrupadas por pasta, com nota e link, e as do briefing (briefing/assets/). Sem pastas,
  abra e olhe todas antes de desenhar. Com pastas, o nome diz o contexto: olhe as fora de pasta e as das pastas que
  tocam no que vai desenhar.
- Se o usuario apontar uma pasta ("usa as referencias de Checkout"), use so ela: ler_referencias com a pasta.
- Achou referencia pesquisando na web? Junte com adicionar_referencia (link de imagem ou de pagina), com uma nota
  dizendo o que aproveitar dela e, havendo pastas, na do contexto.
- Pediram para organizar o quadro? mover_referencia leva uma imagem (com nota e link) para outra pasta, criando a
  pasta se faltar.
`.trim(),
}

export type Topic = keyof typeof TOPICS
