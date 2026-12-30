SVG e ícone de aplicativo:

Ícone de interface (seta, lixeira, sino) não se desenha: use buscar_icone e adicionar_icone. Desenhe só o que é da
marca: logo, símbolo, ícone do aplicativo, ilustração.

Como desenhar um SVG que presta:
- viewBox sempre, com números inteiros: 0 0 1024 1024 para ícone de aplicativo, 0 0 24 24 para símbolo pequeno.
- formas simples primeiro (rect com rx, circle, path com poucos pontos). Una as que têm a mesma cor.
- uma ideia por desenho: duas formas que se encaixam valem mais que cinco soltas. Teste: dá para descrever em uma frase?
- traço da mesma espessura no desenho todo, com stroke-linecap="round" se a marca for macia.
- alinhe pelo olho: círculo e triângulo ficam um pouco maiores que o quadrado para parecerem do mesmo tamanho.
- sem <text> (converta em path), sem imagem embutida, sem nada da internet.
- animado: @keyframes num <style> dentro do SVG, com transform-box: fill-box e transform-origin: center.

Ícone de aplicativo:
1. Pergunte ou deduza do briefing o que o aplicativo faz e escreva a ideia do ícone em uma frase.
2. Faça 3 caminhos bem diferentes (o objeto, a letra, a ideia abstrata) em assets/icone-a.svg, -b e -c, e mostre os três
   numa tela para o usuário escolher. Ele aponta, não desenha.
3. O escolhido: 1024 x 1024, fundo próprio em rect com rx entre 200 e 240, o desenho no meio com 15 a 20% de respiro.
   Duas ou três cores dos tokens. Contraste forte entre desenho e fundo.
4. Faça também o símbolo: a mesma figura numa cor só, com fill="currentColor", sem o fundo.
5. gerar_icone_app grava icon.svg, PNG de 16 a 512, .ico e, com o símbolo, black.svg e white.svg em assets/icone/.
6. Olhe a tira que volta: em 16 px ainda dá para reconhecer? Se não, tire detalhe ou engrosse, e gere de novo.
   Precisa funcionar em fundo escuro e em fundo claro.

ver_tela abre qualquer .svg da versão, grande e pequeno, nos dois fundos, e avisa o que quebra fora daqui.
