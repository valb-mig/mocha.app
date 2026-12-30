Movimento e JS nas telas:

O usuário é dev, não designer: ele descreve a ideia, e o movimento é decisão sua. Escolha, mostre e diga em notas.md
por que escolheu. Movimento serve para explicar (de onde veio, para onde foi, o que mudou). Na dúvida, menos.

Peças prontas, sem escrever JS. Ponha <script src="interacao.js"></script> no <head> (depois de partes.js, se houver;
nos componentes e partes, "../interacao.js") e use os atributos. O mocha grava o interacao.js; nunca edite.
- data-abre="#id" num botão abre e fecha o que tem esse id. <dialog id> vira modal; <dialog data-gaveta="direita">
  (ou esquerda, baixo) vira gaveta; qualquer outro elemento com hidden vira menu. Esc, clique fora, foco e setas do
  teclado já funcionam. data-fecha num botão de dentro fecha.
- data-abas em volta de botões com data-aba="#painel": abas. Os outros painéis começam com hidden.
- data-ordenar numa lista: os filhos se arrastam, com mouse e toque, e Alt + setas no teclado. data-ordenar="tarefas"
  em várias listas deixa passar de uma para outra. data-alca=".pega" arrasta só por esse pedaço. O vão ganha a classe
  mocha-vao e o item na mão, mocha-levado: pinte as duas no componente.
- data-avisa="#id" num botão mostra um recado (elemento com hidden) por 4 s; data-tempo="2000" muda.
- data-entrada num grupo: os filhos entram em sequência. data-entrada="rolar": cada um quando aparece na rolagem.
- Eventos para reagir: abriu, fechou, trocou, ordenou (detail: item, de, para, posicao). Em JS: mocha.abrir(el),
  mocha.fechar(el), mocha.avisar(el), mocha.animar(el, { opacity: [0, 1] }, { duration: 0.2 }),
  mocha.sequencia(0.04), mocha.ligar(el) depois de criar HTML novo.
O kit de criar_blend do zero já traz modal, menu, abas, lista e recado com o visual ligado aos tokens.

Quanto dura: use os tokens, var(--duration-*) e var(--ease-*). Versão antiga não tem: acrescente com definir_tokens
durations rapida 140ms, media 220ms, lenta 360ms, e easings entra cubic-bezier(0.2, 0.8, 0.2, 1) e sai
cubic-bezier(0.4, 0, 1, 1). As peças prontas leem esses nomes: mudar o token muda o app inteiro.
- rapida: resposta ao toque (hover, apertar, foco) e tudo que fecha. media: o que abre. lenta: entrada da tela.
- entrada da tela: até uns 500 ms no total, só nos primeiros 6 a 8 itens.
- distância curta: 8 a 24 px. Um elemento que atravessa a tela só quando a posição é a notícia.

O que não pesa:
- anime transform e opacity. width, height, top, left e margin refazem o layout a cada quadro.
- blur animado, ou backdrop-filter sobre algo que se mexe, pesa muito: use uma imagem já desfocada e anime opacity.
- sem parar, só o que significa algo agora (tocando, carregando).
- termine sempre com: @media (prefers-reduced-motion: reduce) { ... { animation: none; transition: none; } }
  As peças prontas já respeitam isso.

Movimento próprio, quando nenhuma peça serve:
- @keyframes, animation e transition moram no componente, nunca na tela.
- Estado é classe ou atributo (data-aberto, aria-expanded, hidden): o JS troca o estado, o CSS faz o movimento.
- JS curto vai num <script> no fim do <body>. JS que duas telas usam vai num arquivo da versão (filtros.js), gravado
  com escrever_arquivo_blend. Sem CDN: a tela tem que abrir sem internet.
- Quem implementar vai ler esse JS: um comportamento por função, nomes claros.

Confira, não imagine:
- ver_animacao mostra a entrada quadro a quadro; com depois_de, o que um gesto provoca. Olhe o primeiro quadro, o meio
  e o fim: nada pode piscar, pular ou cobrir texto. Trate os avisos.
- usar_tela faz o caminho inteiro (abrir, digitar, arrastar, soltar) e devolve os erros de JS. Confira também Escape
  fechando o que abriu e o estado depois de soltar.
