import type { Tokens } from './schema.ts'

/** Tokens da primeira versao de um blend criado do zero. */
export const STARTER_TOKENS: Tokens = {
  colors: [
    { name: 'bg', value: '#14110f', group: 'base' },
    { name: 'surface', value: '#1f1a17', group: 'base' },
    { name: 'border', value: '#3a322c', group: 'base' },
    { name: 'text', value: '#f2ebe1', group: 'base' },
    { name: 'muted', value: '#a39486', group: 'base' },
    { name: 'primary', value: '#d08a4e', group: 'acento' },
    { name: 'on-primary', value: '#1a120c', group: 'acento' },
    { name: 'success', value: '#7fb069', group: 'estado' },
    { name: 'danger', value: '#d4705a', group: 'estado' },
  ],
  fonts: [
    { name: 'heading', family: 'Fraunces', fallback: 'serif', weights: [400, 600], source: 'google' },
    { name: 'body', family: 'Inter', fallback: 'system-ui, sans-serif', weights: [400, 500, 600], source: 'google' },
  ],
  radii: [
    { name: 'sm', value: '6px' },
    { name: 'md', value: '10px' },
  ],
  spacing: [
    { name: '1', value: '4px' },
    { name: '2', value: '8px' },
    { name: '3', value: '12px' },
    { name: '4', value: '16px' },
    { name: '6', value: '24px' },
    { name: '8', value: '32px' },
  ],
  shadows: [{ name: 'card', value: '0 1px 2px rgb(0 0 0 / 0.35)' }],
}

/** Um `componentes/<nome>.html`: CSS no `<style data-componente>`, uma secao por variante. */
function component(title: string, description: string, css: string, body: string): string {
  return `<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8">
  <title>${title}</title>
  <meta name="description" content="${escapeHtml(description)}">
  <link rel="stylesheet" href="../tokens.css">
  <link rel="stylesheet" href="../componentes.css">
  <style data-componente>
${css.trim().replace(/^/gm, '    ')}
  </style>
</head>
<body>
${body.trim().replace(/^/gm, '  ')}
</body>
</html>
`
}

/** O kit de um blend criado do zero: tela nenhuma pinta sozinha. */
export const STARTER_COMPONENTS: Record<string, string> = {
  'base.html': component(
    'Base',
    'Fundo, texto e títulos da página. Vale para todas as telas.',
    `
/* Tema da pagina: barras de rolagem e controles nativos seguem. */
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--color-bg); color: var(--color-text); font: 15px/1.5 var(--font-body); }
h1, h2, h3 { margin: 0; font-family: var(--font-heading); font-weight: 600; line-height: 1.15; }
h1 { font-size: 40px; }
h2 { font-size: 26px; }
h3 { font-size: 19px; }
p { margin: 0; }
a { color: var(--color-primary); }
.texto-suave { color: var(--color-muted); }`,
    `
<section data-variante="Títulos">
  <h1>Título da tela</h1>
  <h2>Seção</h2>
  <h3>Subseção</h3>
</section>
<section data-variante="Texto">
  <p>Texto corrido da interface, com <a href="#">um link</a>.</p>
  <p class="texto-suave">Texto de apoio, mais apagado.</p>
</section>`,
  ),
  'botao.html': component(
    'Botão',
    'Ação. Um primário por área; fantasma para ações discretas.',
    `
.botao {
  display: inline-flex; align-items: center; justify-content: center; gap: var(--space-2);
  height: 40px; padding: 0 var(--space-4); border: 1px solid var(--color-border); border-radius: var(--radius-sm);
  background: var(--color-surface); color: var(--color-text); font: 500 14px var(--font-body); cursor: pointer;
  transition: background 150ms, border-color 150ms;
}
.botao:hover { border-color: var(--color-muted); }
.botao--primario { border-color: transparent; background: var(--color-primary); color: var(--color-on-primary); }
.botao--primario:hover { border-color: transparent; filter: brightness(1.08); }
.botao--fantasma { border-color: transparent; background: transparent; }
.botao--fantasma:hover { border-color: transparent; background: var(--color-surface); }
.botao:disabled { opacity: 0.45; cursor: not-allowed; }`,
    `
<section data-variante="Primário"><button class="botao botao--primario">Salvar</button></section>
<section data-variante="Secundário"><button class="botao">Cancelar</button></section>
<section data-variante="Fantasma"><button class="botao botao--fantasma">Ver mais</button></section>
<section data-variante="Desabilitado"><button class="botao botao--primario" disabled>Salvar</button></section>`,
  ),
  'campo.html': component(
    'Campo',
    'Entrada de texto com rótulo, ajuda e estado de erro.',
    `
.campo { display: flex; flex-direction: column; gap: var(--space-1); width: 100%; }
.campo__rotulo { color: var(--color-text); font-size: 13px; font-weight: 500; }
.campo__entrada {
  height: 40px; padding: 0 var(--space-3); border: 1px solid var(--color-border); border-radius: var(--radius-sm);
  outline: none; background: var(--color-bg); color: var(--color-text); font: 15px var(--font-body);
}
.campo__entrada:focus { border-color: var(--color-primary); }
.campo__ajuda { color: var(--color-muted); font-size: 13px; }
.campo--erro .campo__entrada { border-color: var(--color-danger); }
.campo--erro .campo__ajuda { color: var(--color-danger); }`,
    `
<section data-variante="Padrão">
  <label class="campo"><span class="campo__rotulo">Nome</span><input class="campo__entrada" placeholder="Seu nome"></label>
</section>
<section data-variante="Com ajuda">
  <label class="campo"><span class="campo__rotulo">E-mail</span><input class="campo__entrada" value="ana@exemplo.com"><span class="campo__ajuda">Só para avisos.</span></label>
</section>
<section data-variante="Erro">
  <label class="campo campo--erro"><span class="campo__rotulo">Senha</span><input class="campo__entrada" type="password" value="123"><span class="campo__ajuda">Use 8 caracteres ou mais.</span></label>
</section>`,
  ),
  'caixa.html': component(
    'Caixa',
    'Agrupa conteúdo relacionado numa superfície. Ações no rodapé, à direita.',
    `
.caixa {
  display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-6);
  border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface);
  box-shadow: var(--shadow-card);
}
.caixa__titulo { font: 600 19px/1.2 var(--font-heading); }
.caixa__acoes { display: flex; justify-content: flex-end; gap: var(--space-2); margin-top: var(--space-2); }`,
    `
<section data-variante="Simples">
  <div class="caixa"><h3 class="caixa__titulo">Resumo</h3><p class="texto-suave">Três pedidos hoje, um esperando.</p></div>
</section>
<section data-variante="Com ações">
  <div class="caixa">
    <h3 class="caixa__titulo">Excluir projeto</h3>
    <p class="texto-suave">Os arquivos vão para a lixeira.</p>
    <div class="caixa__acoes"><button class="botao botao--fantasma">Cancelar</button><button class="botao botao--primario">Excluir</button></div>
  </div>
</section>`,
  ),
  'alerta.html': component(
    'Alerta',
    'Mensagem na página: informação, sucesso ou erro. Curta, com o que fazer.',
    `
.alerta {
  display: flex; flex-direction: column; gap: var(--space-1); padding: var(--space-3) var(--space-4);
  border: 1px solid var(--color-border); border-left: 3px solid var(--color-primary); border-radius: var(--radius-sm);
  background: var(--color-surface); font-size: 14px;
}
.alerta__titulo { font-weight: 600; }
.alerta--sucesso { border-left-color: var(--color-success); }
.alerta--erro { border-left-color: var(--color-danger); }`,
    `
<section data-variante="Informação"><div class="alerta"><span class="alerta__titulo">Novidade</span>A agenda agora mostra feriados.</div></section>
<section data-variante="Sucesso"><div class="alerta alerta--sucesso"><span class="alerta__titulo">Salvo</span>As mudanças já estão valendo.</div></section>
<section data-variante="Erro"><div class="alerta alerta--erro"><span class="alerta__titulo">Não deu para salvar</span>Confira sua conexão e tente de novo.</div></section>`,
  ),
  'modal.html': component(
    'Modal',
    'Decisão que interrompe a tela. Título, uma frase e no máximo duas ações.',
    `
.modal-fundo {
  position: fixed; inset: 0; display: grid; place-items: center; padding: var(--space-6);
  background: color-mix(in srgb, var(--color-bg) 70%, transparent);
}
/* Preso ao bloco em volta, para mostrar o modal dentro de uma tela ou da vitrine. */
.modal-fundo--contido { position: relative; inset: auto; width: 100%; min-height: 280px; }
.modal {
  display: flex; flex-direction: column; gap: var(--space-3); width: 100%; max-width: 420px; padding: var(--space-6);
  border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface);
  box-shadow: var(--shadow-card);
}
.modal__titulo { font: 600 21px/1.2 var(--font-heading); }
.modal__acoes { display: flex; justify-content: flex-end; gap: var(--space-2); margin-top: var(--space-3); }`,
    `
<section data-variante="Confirmação">
  <div class="modal-fundo modal-fundo--contido">
    <div class="modal">
      <h2 class="modal__titulo">Sair sem salvar?</h2>
      <p class="texto-suave">O que você escreveu nesta página vai se perder.</p>
      <div class="modal__acoes"><button class="botao botao--fantasma">Voltar</button><button class="botao botao--primario">Sair</button></div>
    </div>
  </div>
</section>`,
  ),
}

/** O kit de uma peca unica: a base e a prancha que apresenta a peca. */
export const STARTER_PIECE_COMPONENTS: Record<string, string> = {
  'base.html': STARTER_COMPONENTS['base.html']!,
  'prancha.html': component(
    'Prancha',
    'Apresenta a peça: grande no centro, sobre o fundo escuro ou claro, com uma legenda curta embaixo.',
    `
.prancha {
  display: flex; flex-direction: column; align-items: center; justify-content: center; gap: var(--space-6);
  min-height: 100vh; padding: var(--space-8); background: var(--color-bg); color: var(--color-text);
}
.prancha--clara { background: var(--color-text); color: var(--color-bg); }
.prancha__peca { width: min(420px, 60vw); height: auto; }
.prancha__legenda { max-width: 480px; color: var(--color-muted); font-size: 14px; text-align: center; }
.prancha--clara .prancha__legenda { color: var(--color-border); }`,
    `
<section data-variante="Escura">
  <div class="prancha" style="min-height: 200px; width: 100%"><p class="prancha__legenda">A peça vai aqui, grande.</p></div>
</section>
<section data-variante="Clara">
  <div class="prancha prancha--clara" style="min-height: 200px; width: 100%"><p class="prancha__legenda">A mesma peça no fundo claro.</p></div>
</section>`,
  ),
}

/** Peca de exemplo: um selo com as iniciais, para a prancha nao nascer vazia. */
export function starterPieceSvg(title: string): string {
  const initials = title
    .split(/\s+/)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase() ?? '')
    .join('')
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 200">
  <rect width="200" height="200" rx="44" fill="#d08a4e"/>
  <text x="100" y="124" text-anchor="middle" font-family="Georgia, serif" font-size="72" font-weight="600" fill="#1a120c">${escapeHtml(initials)}</text>
</svg>
`
}

/** Primeira prancha de uma peca unica: a peca de `assets/` em destaque. */
export function starterPiece(title: string): string {
  const name = escapeHtml(title)
  return `<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Peça</title>
  <link rel="stylesheet" href="tokens.css">
  <link rel="stylesheet" href="componentes.css">
</head>
<body>
  <main class="prancha">
    <img class="prancha__peca" src="assets/peca.svg" alt="${name}">
    <p class="prancha__legenda">Primeira versão de ${name}. A peça é o arquivo em assets/; as pranchas mostram construção, variações e aplicações.</p>
  </main>
</body>
</html>
`
}

/** Primeira tela: so layout no <style>, o visual todo vem dos componentes. */
export function starterScreen(title: string): string {
  const name = escapeHtml(title)
  return `<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${name}</title>
  <link rel="stylesheet" href="tokens.css">
  <link rel="stylesheet" href="componentes.css">
  <style>
    /* So layout: cor, fonte e borda vem dos componentes. */
    .pagina { display: flex; flex-direction: column; gap: var(--space-6); max-width: 960px; margin: 0 auto; padding: var(--space-8) var(--space-6); }
    .topo { display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between; gap: var(--space-4); }
    .acoes { display: flex; gap: var(--space-2); }
    .grade { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: var(--space-4); }
  </style>
</head>
<body>
  <main class="pagina">
    <header class="topo">
      <div>
        <h1>${name}</h1>
        <p class="texto-suave">Primeira versão. Descreva as telas no briefing e peça a um agente para montar o blend.</p>
      </div>
      <div class="acoes">
        <button class="botao botao--fantasma">Secundário</button>
        <button class="botao botao--primario">Principal</button>
      </div>
    </header>
    <div class="alerta"><span class="alerta__titulo">Componentes primeiro</span>Cada peça visual mora em componentes/; esta tela só arruma.</div>
    <div class="grade">
      <section class="caixa">
        <h2 class="caixa__titulo">Caixa</h2>
        <label class="campo"><span class="campo__rotulo">Campo</span><input class="campo__entrada" placeholder="Digite aqui"></label>
        <div class="caixa__acoes"><button class="botao botao--fantasma">Cancelar</button><button class="botao botao--primario">Salvar</button></div>
      </section>
      <section class="caixa">
        <h2 class="caixa__titulo">Outra caixa</h2>
        <p class="texto-suave">Telas montam a página juntando componentes; o que faltar vira componente novo.</p>
      </section>
    </div>
  </main>
</body>
</html>
`
}

export function blankScreen(title: string): string {
  const name = escapeHtml(title)
  return `<!doctype html>
<html lang="pt-BR">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${name}</title>
  <link rel="stylesheet" href="tokens.css">
  <link rel="stylesheet" href="componentes.css">
  <style>
    .pagina { display: flex; flex-direction: column; gap: var(--space-2); max-width: 960px; margin: 0 auto; padding: var(--space-8) var(--space-6); }
  </style>
</head>
<body>
  <main class="pagina">
    <h1>${name}</h1>
    <p class="texto-suave">Só a base: crie os componentes que o briefing pede e monte as telas com eles.</p>
  </main>
</body>
</html>
`
}

export function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`)
}
