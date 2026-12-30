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
