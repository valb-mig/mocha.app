Movimento e JS nas telas:

O usuário é dev, não designer: ele descreve a ideia, e o movimento é decisão sua. Escolha, mostre e diga em notas.md
por que escolheu. Movimento serve para explicar (de onde veio, para onde foi, o que mudou). Na dúvida, menos.

Quanto dura:
- resposta ao toque (hover, apertar, foco): 100 a 160 ms.
- abrir e fechar (menu, modal, gaveta, aviso): 180 a 280 ms; fechar um pouco mais rápido que abrir.
- entrada da tela: até uns 500 ms no total, com 30 a 60 ms entre um item e o próximo, e só nos primeiros 6 a 8.
- entrada usa ease-out: cubic-bezier(.2, .8, .2, 1). Saída usa ease-in. Linear só no que gira ou corre sem parar.
- distância curta: 8 a 24 px. Um elemento que atravessa a tela só quando a posição é a notícia.

O que não pesa:
- anime transform e opacity. width, height, top, left e margin refazem o layout a cada quadro.
- blur animado, ou backdrop-filter sobre algo que se mexe, pesa muito: use uma imagem já desfocada e anime opacity.
- sem parar, só o que significa algo agora (tocando, carregando).
- termine sempre com: @media (prefers-reduced-motion: reduce) { ... { animation: none; transition: none; } }

Onde mora:
- @keyframes, animation e transition moram no componente, nunca na tela. A tela só põe a classe e, numa sequência,
  style="--i: 2", que o componente usa em animation-delay: calc(var(--i) * 40ms).
- Estado é classe ou atributo (data-aberto, aria-expanded, hidden): o JS troca o estado, o CSS faz o movimento.
- JS curto vai num <script> no fim do <body>. JS que duas telas usam vai num arquivo da versão (abas.js), gravado com
  escrever_arquivo_blend e carregado com <script src="abas.js" defer></script>. Sem CDN: a tela tem que abrir sem internet.
- Quem implementar vai ler esse JS: um comportamento por função, nomes claros.

Arrastar e ordenar: use eventos de ponteiro, que valem para mouse e toque.
  item.onpointerdown = (e) => { item.setPointerCapture(e.pointerId); /* guarde o ponto de partida */ }
  item.onpointermove = (e) => { /* item.style.transform = `translate(${dx}px, ${dy}px)` */ }
  item.onpointerup = (e) => { /* mude a ordem no HTML e tire o transform */ }
- touch-action: none no que se arrasta. cursor: grab, e grabbing enquanto arrasta.
- mostre onde vai cair (um vão ou uma linha) antes de soltar, e o item arrastado acima dos outros, com sombra.
- os vizinhos abrem espaço com transition em transform, 150 a 200 ms.
- dê também um jeito sem arrastar (botões ou teclado).

Confira, não imagine:
- ver_animacao mostra a entrada quadro a quadro; com depois_de, o que um gesto provoca. Olhe o primeiro quadro, o meio
  e o fim: nada pode piscar, pular ou cobrir texto. Trate os avisos.
- usar_tela faz o caminho inteiro (abrir, digitar, arrastar, soltar) e devolve os erros de JS. Confira também Escape
  fechando o que abriu e o estado depois de soltar.
