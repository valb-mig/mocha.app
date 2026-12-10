import { about, checkScreen, lineAt, type CoherenceIssue } from './components.ts'
import { basename } from './fs.ts'

export interface PartInfo {
  file: string
  path: string
  name: string
  title: string
  description: string
  params: string[]
  body: string
}

const PARAM = /\{\{\s*([\w-]+)\s*\}\}/g
const USE = /<mocha-parte\b([^>]*)>/gi

export function parsePart(file: string, path: string, html: string): PartInfo {
  const body = (/<body\b[^>]*>([\s\S]*?)<\/body>/i.exec(html)?.[1] ?? html).replace(/<script\b[\s\S]*?<\/script>/gi, '').trim()
  const { name: title, description } = about(html, file)
  return {
    file,
    path,
    name: basename(file, '.html'),
    title,
    description,
    params: [...new Set([...body.matchAll(PARAM)].map((m) => m[1]!))],
    body,
  }
}

const RUNTIME = `
const escape = (text) => text.replace(/[&<>"']/g, (c) => '&#' + c.charCodeAt(0) + ';')
const fill = (html, el) => html.replace(/\\{\\{\\s*([\\w-]+)\\s*\\}\\}/g, (_, key) => escape(el.getAttribute(key) ?? ''))
const expand = () => {
  for (let depth = 0; depth < 8; depth++) {
    const found = document.querySelectorAll('mocha-parte')
    if (!found.length) return
    for (const el of found) {
      const name = el.getAttribute('nome') ?? ''
      const html = partes[name]
      if (html === undefined) {
        console.warn('mocha: a parte "' + name + '" nao existe')
        el.remove()
        continue
      }
      const template = document.createElement('template')
      template.innerHTML = fill(html, el)
      const slot = template.content.querySelector('slot')
      if (slot) slot.replaceWith(...el.childNodes)
      for (const node of template.content.children) node.setAttribute('data-parte', name)
      el.replaceWith(template.content)
    }
  }
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', expand)
else expand()
`

export function partsToJs(parts: PartInfo[]): string {
  const bodies = Object.fromEntries(parts.map((p) => [p.name, p.body]))
  return [
    '/* Gerado pelo mocha a partir de partes/*.html. Edite as partes, nao este arquivo. */',
    '(() => {',
    `const partes = ${JSON.stringify(bodies, null, 2)}`,
    RUNTIME.trim(),
    '})()',
    '',
  ].join('\n')
}

export function checkPart(file: string, html: string, known: Set<string>): CoherenceIssue[] {
  const issues = checkScreen(file, html, known).filter((i) => i.kind !== 'link' && (i.kind !== 'visual' || !/<style>/.test(i.message)))
  if (!/href\s*=\s*["']\.\.\/componentes\.css["']/i.test(html)) {
    issues.push({ file, line: 1, kind: 'link', message: 'a parte não linka ../componentes.css: a vitrine fica sem estilo' })
  }
  for (const m of html.matchAll(/<style\b/gi)) {
    issues.push({
      file,
      line: lineAt(html, m.index!),
      kind: 'parte',
      message: '<style> numa parte não vai junto para a tela: o visual e o arranjo interno moram num componente',
    })
  }
  return issues.sort((a, b) => a.line - b.line)
}

export function checkPartUse(file: string, html: string, names: Set<string>, script: string): CoherenceIssue[] {
  const issues: CoherenceIssue[] = []
  const uses = [...html.matchAll(USE)]
  for (const m of uses) {
    const name = /\bnome\s*=\s*["']([^"']*)["']/i.exec(m[1]!)?.[1]
    const line = lineAt(html, m.index!)
    if (!name) issues.push({ file, line, kind: 'parte', message: '<mocha-parte> sem nome=""' })
    else if (!names.has(name)) issues.push({ file, line, kind: 'parte', message: `a parte "${name}" não existe em partes/` })
  }
  const linked = new RegExp(`<script\\b[^>]*src\\s*=\\s*["']${script.replace(/[.]/g, '\\.')}["']`, 'i').test(html)
  if (uses.length && !linked) {
    issues.push({ file, line: lineAt(html, uses[0]!.index!), kind: 'link', message: `usa <mocha-parte> mas não carrega ${script}` })
  }
  return issues
}
