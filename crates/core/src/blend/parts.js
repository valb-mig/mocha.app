/* Gerado pelo mocha a partir de partes/*.html. Edite as partes, nao este arquivo. */
(() => {
const partes = {{partes}}
const escape = (text) => text.replace(/[&<>"']/g, (c) => '&#' + c.charCodeAt(0) + ';')
const fill = (html, el) => html.replace(/\{\{\s*([\w-]+)\s*\}\}/g, (_, key) => escape(el.getAttribute(key) ?? ''))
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
})()
