import { basename } from './fs.ts'
import { decodeEntities } from './web.ts'

/*
 * A camada do meio do blend: tokens -> componentes -> telas. Cada componente e
 * um `componentes/<nome>.html` com o CSS num `<style data-componente>` e cada
 * variante num `<section data-variante>`; o `componentes.css` junta os CSS. A
 * tela so arruma (layout); quem pinta e o componente.
 */

export interface ComponentInfo {
  /** Relativo a pasta `componentes/`. */
  file: string
  path: string
  name: string
  description: string
  /** Classes que o CSS do componente define: o que as telas podem usar. */
  classes: string[]
  variants: string[]
  css: string
}

export interface CoherenceIssue {
  /** Relativo a pasta da versao: `index.html`, `componentes/botao.html`. */
  file: string
  line: number
  kind: 'visual' | 'cor' | 'classe' | 'elemento' | 'link' | 'componente' | 'parte' | 'icone'
  message: string
}

const STYLE_BLOCK = /<style\b([^>]*)>([\s\S]*?)<\/style>/gi

/** Propriedades que pintam: na tela, so em componente. */
const VISUAL =
  /^(color|background(-[a-z-]+)?|border(?!-collapse|-spacing)(-[a-z-]+)?|outline(-[a-z-]+)?|box-shadow|text-shadow|font(-[a-z-]+)?|letter-spacing|line-height|text-(decoration|transform)(-[a-z-]+)?|opacity|fill|stroke(-[a-z-]+)?|filter|backdrop-filter|mix-blend-mode|transition(-[a-z-]+)?|animation(-[a-z-]+)?)$/

const RAW_COLOR = /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch)\(/i

/** Elementos que sempre pedem um componente. */
const CONTROLS = /<(button|input|select|textarea|dialog)\b([^>]*)>/gi

export const lineAt = (text: string, index: number) => text.slice(0, index).split('\n').length

const stripComments = (css: string) => css.replace(/\/\*[\s\S]*?\*\//g, (c) => c.replace(/[^\n]/g, ' '))

/** `.botao`, `.botao--primario` dos seletores de um CSS (`40.5em` e `url(a.css)` ficam de fora). */
export function classesIn(css: string): string[] {
  const out = new Set<string>()
  for (const [selector] of stripComments(css).matchAll(/[^{}]+(?=\{)/g)) {
    for (const m of selector.matchAll(/\.(-?[_a-zA-Z][\w-]*)/g)) out.add(m[1]!)
  }
  return [...out].sort()
}

export function about(html: string, file: string): { name: string; description: string } {
  const title = /<title[^>]*>([^<]*)<\/title>/i.exec(html)?.[1]?.trim()
  const description = /<meta\b[^>]*name\s*=\s*["']description["'][^>]*>/i.exec(html)?.[0]
  return {
    name: title ? decodeEntities(title) : basename(file, '.html'),
    description: decodeEntities(/content\s*=\s*"([^"]*)"/i.exec(description ?? '')?.[1] ?? ''),
  }
}

export function parseComponent(file: string, path: string, html: string): ComponentInfo {
  const css = [...html.matchAll(STYLE_BLOCK)]
    .filter((m) => /\bdata-componente\b/i.test(m[1]!))
    .map((m) => dedent(m[2]!))
    .join('\n\n')
  return {
    file,
    path,
    ...about(html, file),
    classes: classesIn(css),
    variants: [...html.matchAll(/\bdata-variante\s*=\s*"([^"]*)"/gi)].map((m) => decodeEntities(m[1]!)),
    css,
  }
}

/** Tira a indentacao comum: o CSS vem de dentro do `<style>`. */
function dedent(text: string): string {
  const lines = text.replace(/^\s*\n|\s+$/g, '').split('\n')
  const indent = Math.min(...lines.filter((l) => l.trim()).map((l) => /^\s*/.exec(l)![0].length))
  return lines.map((l) => l.slice(indent)).join('\n')
}

/** `base.html` primeiro (reset e tipografia), o resto pelo nome do arquivo. */
export function componentOrder(a: { file: string }, b: { file: string }): number {
  return Number(b.file === 'base.html') - Number(a.file === 'base.html') || a.file.localeCompare(b.file)
}

/**
 * Vitrine: so pega nos arquivos de `componentes/`, os unicos com
 * `[data-variante]`. Cada variante vira um bloco com o nome em cima, na cor do
 * texto do proprio componente, no app ou abrindo o arquivo num navegador.
 */
const VITRINE = `/* Vitrine: so vale nos arquivos de componentes/, que mostram cada variante num <section data-variante>. */
body:has(> [data-variante]) { display: flex; flex-direction: column; gap: 32px; margin: 0; padding: 32px 40px 48px; min-height: 100vh; box-sizing: border-box; }
[data-variante] { position: relative; display: flex; flex-direction: column; align-items: flex-start; gap: 12px; padding-top: 30px; border-top: 1px dashed color-mix(in srgb, currentColor 22%, transparent); }
[data-variante]::before { content: attr(data-variante); position: absolute; top: 9px; left: 0; font: 500 11px/1 ui-monospace, monospace; letter-spacing: 0.04em; opacity: 0.55; }
`

/** O `componentes.css`: o CSS de cada componente, na ordem de `componentOrder`, e a vitrine. */
export function componentsToCss(components: ComponentInfo[]): string {
  const parts = components.map((c) => `/* ${c.name} (componentes/${c.file}) */\n${c.css}\n`)
  return [
    '/* Gerado pelo mocha a partir de componentes/*.html. Edite os componentes, nao este arquivo. */',
    '',
    ...parts,
    VITRINE,
  ].join('\n')
}

/** Cada `prop: valor` de um CSS, com a posicao no texto. */
function* declarations(css: string, offset: number): Generator<{ prop: string; value: string; index: number }> {
  for (const block of stripComments(css).matchAll(/\{([^{}]*)\}/g)) {
    const start = offset + block.index! + 1
    for (const d of block[1]!.matchAll(/([-\w]+)\s*:\s*([^;]+)/g)) {
      yield { prop: d[1]!.toLowerCase(), value: d[2]!.trim(), index: start + d.index! }
    }
  }
}

function inlineDeclarations(style: string, offset: number) {
  return declarations(`{${style}}`, offset - 1)
}

/** Componente: so tokens, e alguma variante para a vitrine. */
export function checkComponent(file: string, html: string): CoherenceIssue[] {
  const issues: CoherenceIssue[] = []
  const at = (index: number, kind: CoherenceIssue['kind'], message: string) =>
    issues.push({ file, line: lineAt(html, index), kind, message })
  const styles = [...html.matchAll(STYLE_BLOCK)].filter((m) => /\bdata-componente\b/i.test(m[1]!))
  if (!styles.length) at(0, 'componente', 'sem <style data-componente>: o componente não tem CSS')
  if (!/\bdata-variante\s*=/i.test(html)) at(0, 'componente', 'sem <section data-variante>: a vitrine fica vazia')
  // Sem isto o WebKit desenha barra de rolagem e controle nativo no tema claro, mesmo num blend escuro.
  if (file === 'componentes/base.html' && !styles.some((s) => /color-scheme\s*:/i.test(s[2]!))) {
    at(0, 'componente', 'a base não declara color-scheme (dark ou light): barras de rolagem e controles nativos ficam no tema claro')
  }
  for (const style of styles) {
    for (const d of declarations(style[2]!, style.index! + style[0].indexOf('>') + 1)) {
      if (RAW_COLOR.test(d.value)) at(d.index, 'cor', `cor solta em ${d.prop}: ${d.value}; use var(--color-*)`)
    }
  }
  return issues
}

/**
 * Tela: o `<style>` dela so arruma, o visual vem dos componentes. `known` sao
 * as classes de todos os componentes da versao.
 */
export function checkScreen(file: string, html: string, known: Set<string>): CoherenceIssue[] {
  const issues: CoherenceIssue[] = []
  const at = (index: number, kind: CoherenceIssue['kind'], message: string) =>
    issues.push({ file, line: lineAt(html, index), kind, message })
  const check = (d: { prop: string; value: string; index: number }, where: string) => {
    if (d.prop.startsWith('--')) {
      if (RAW_COLOR.test(d.value)) at(d.index, 'cor', `cor solta em ${d.prop}: ${d.value}`)
    } else if (VISUAL.test(d.prop)) {
      at(d.index, 'visual', `${d.prop} ${where}: isso é de componente`)
    } else if (RAW_COLOR.test(d.value)) {
      at(d.index, 'cor', `cor solta em ${d.prop}: ${d.value}`)
    }
  }

  if (!/href\s*=\s*["']componentes\.css["']/i.test(html)) at(0, 'link', 'a tela não linka componentes.css')

  const own = new Set<string>()
  for (const style of html.matchAll(STYLE_BLOCK)) {
    const start = style.index! + style[0].indexOf('>') + 1
    if (/\bdata-componente\b/i.test(style[1]!)) {
      at(start, 'componente', '<style data-componente> dentro da tela: mova para componentes/')
      continue
    }
    for (const c of classesIn(style[2]!)) own.add(c)
    for (const d of declarations(style[2]!, start)) check(d, 'no <style> da tela')
  }

  for (const m of html.matchAll(/\sstyle\s*=\s*"([^"]*)"/gi)) {
    for (const d of inlineDeclarations(m[1]!, m.index! + m[0].indexOf('"') + 1)) check(d, 'no style=""')
  }
  for (const m of html.matchAll(/\s(fill|stroke|color)\s*=\s*"([^"]*)"/gi)) {
    if (RAW_COLOR.test(m[2]!)) at(m.index!, 'cor', `cor solta em ${m[1]}="${m[2]}"`)
  }

  for (const m of html.matchAll(/\sclass\s*=\s*"([^"]*)"/gi)) {
    for (const name of m[1]!.split(/\s+/).filter(Boolean)) {
      if (!known.has(name) && !own.has(name)) at(m.index!, 'classe', `.${name} não existe em nenhum componente`)
    }
  }

  for (const m of html.matchAll(CONTROLS)) {
    const attrs = m[2]!
    if (/type\s*=\s*["']hidden["']/i.test(attrs)) continue
    const classes = /class\s*=\s*"([^"]*)"/i.exec(attrs)?.[1]?.split(/\s+/) ?? []
    if (!classes.some((c) => known.has(c))) at(m.index!, 'elemento', `<${m[1]!.toLowerCase()}> sem componente`)
  }

  return issues.sort((a, b) => a.line - b.line)
}
