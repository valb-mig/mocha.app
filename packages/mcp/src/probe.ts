export type Problem = {
  tipo: 'rolagem lateral' | 'fora da tela' | 'espremido' | 'texto cortado' | 'reticencias' | 'sobreposto' | 'imagem quebrada' | 'fonte'
  onde: string
  texto?: string
  caixa?: { x: number; y: number; largura: number; altura: number }
  com?: string
  dica?: string
}

export type Report = { largura: number; altura: number; problemas: Problem[]; total: number }

export function probe(width: number): Report {
  const LIMIT = 40
  const found: Problem[] = []

  const label = (el: Element) => {
    const parts: string[] = []
    let node: Element | null = el
    while (node && node !== document.body && parts.length < 3) {
      const classes = [...node.classList].slice(0, 2).map((c) => `.${c}`).join('')
      parts.unshift(node.tagName.toLowerCase() + classes)
      node = node.parentElement
    }
    return parts.join(' > ')
  }

  const own = (el: Element) =>
    [...el.childNodes]
      .filter((n) => n.nodeType === Node.TEXT_NODE)
      .map((n) => n.textContent ?? '')
      .join(' ')
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, 60)

  const box = (r: DOMRect) => ({
    x: Math.round(r.left + scrollX),
    y: Math.round(r.top + scrollY),
    largura: Math.round(r.width),
    altura: Math.round(r.height),
  })

  const clips = (value: string) => value !== 'visible'

  const opaque = (el: Element) => {
    const bg = getComputedStyle(el).backgroundColor
    return bg !== 'transparent' && !/,\s*0\)$/.test(bg)
  }

  const hides = (upper: Element, lower: Element) => {
    for (let p: Element | null = upper; p && !p.contains(lower); p = p.parentElement) {
      if (opaque(p)) return true
    }
    return false
  }

  const clippedX = (el: Element) => {
    for (let p = el.parentElement; p && p !== document.documentElement; p = p.parentElement) {
      if (clips(getComputedStyle(p).overflowX)) return true
    }
    return false
  }

  const squashedFlat = (el: HTMLElement, rect: DOMRect, style: CSSStyleDeclaration) =>
    (rect.height < 1 || rect.width < 1) &&
    (el.scrollHeight > 1 || el.scrollWidth > 1) &&
    (clips(style.overflowX) || clips(style.overflowY))

  const squashedFlex = (el: HTMLElement, style: CSSStyleDeclaration) => {
    const parent = el.parentElement && getComputedStyle(el.parentElement)
    if (!parent || !parent.display.endsWith('flex') || style.flexGrow !== '0' || style.flexShrink === '0') return false
    return parent.flexDirection.startsWith('column')
      ? clips(style.overflowY) && el.scrollHeight > el.clientHeight + 1
      : clips(style.overflowX) && el.scrollWidth > el.clientWidth + 1
  }

  const page = document.documentElement.scrollWidth
  if (page > width + 1) {
    found.push({ tipo: 'rolagem lateral', onde: 'html', dica: `o conteudo tem ${page}px numa tela de ${width}px` })
  }

  const all = [...document.body.querySelectorAll('*')].filter((el) =>
    el.checkVisibility({ opacityProperty: true, visibilityProperty: true }),
  )
  const marks: { el: Element; rect: DOMRect; text: string; place: ReturnType<typeof box> }[] = []

  for (const el of all) {
    const rect = el.getBoundingClientRect()
    const text = own(el)
    const style = getComputedStyle(el)
    const html = el instanceof HTMLElement

    if ((rect.right > width + 1 || rect.left < -1) && rect.width > 0 && !clippedX(el)) {
      found.push({ tipo: 'fora da tela', onde: label(el), texto: text || undefined, caixa: box(rect) })
    }

    const squashed = html && (squashedFlat(el, rect, style) || squashedFlex(el, style))
    if (squashed) {
      found.push({
        tipo: 'espremido',
        onde: label(el),
        texto: (el as HTMLElement).innerText.replace(/\s+/g, ' ').trim().slice(0, 60) || undefined,
        caixa: box(rect),
        dica: 'ficou menor que o conteudo e o overflow corta o resto; num flex, de flex: none (ou flex-shrink: 0) ou um min-height',
      })
    }

    if (html && text && !squashed && (clips(style.overflowX) || clips(style.overflowY))) {
      const cut = el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1
      if (cut) {
        found.push({
          tipo: style.textOverflow === 'ellipsis' ? 'reticencias' : 'texto cortado',
          onde: label(el),
          texto: text,
          caixa: box(rect),
        })
      }
    }

    const control = el.matches('button, input, select, textarea, a[href]')
    if ((text || control) && rect.width > 0 && rect.height > 0) marks.push({ el, rect, text, place: box(rect) })
  }

  for (let i = 0; i < marks.length; i++) {
    for (let j = i + 1; j < marks.length; j++) {
      const a = marks[i]!
      const b = marks[j]!
      if (a.el.contains(b.el) || b.el.contains(a.el)) continue
      const w = Math.min(a.rect.right, b.rect.right) - Math.max(a.rect.left, b.rect.left)
      const h = Math.min(a.rect.bottom, b.rect.bottom) - Math.max(a.rect.top, b.rect.top)
      if (w <= 0 || h <= 0) continue
      const smaller = Math.min(a.rect.width * a.rect.height, b.rect.width * b.rect.height)
      if (w * h < smaller * 0.25) continue
      const x = Math.max(a.rect.left, b.rect.left) + w / 2
      const y = Math.max(a.rect.top, b.rect.top) + h / 2
      if (y < scrollY || y > scrollY + innerHeight) scrollTo(0, y - innerHeight / 2)
      const top = document.elementFromPoint(x - scrollX, y - scrollY)
      const upper = top && (a.el.contains(top) ? a : b.el.contains(top) ? b : null)
      if (!upper) continue
      const lower = upper === a ? b : a
      if (hides(upper.el, lower.el)) continue
      found.push({
        tipo: 'sobreposto',
        onde: label(a.el),
        texto: a.text || undefined,
        caixa: a.place,
        com: `${label(b.el)}${b.text ? ` "${b.text}"` : ''}`,
      })
    }
  }

  scrollTo(0, 0)

  for (const img of [...document.images]) {
    if (img.complete && img.naturalWidth === 0) {
      found.push({ tipo: 'imagem quebrada', onde: label(img), dica: img.currentSrc || img.src })
    }
  }

  const fonts = new Set([...document.fonts].filter((f) => f.status === 'error').map((f) => f.family))
  for (const family of fonts) found.push({ tipo: 'fonte', onde: family, dica: 'a fonte nao carregou' })

  const order: Problem['tipo'][] = ['rolagem lateral', 'fora da tela', 'espremido', 'texto cortado', 'sobreposto', 'imagem quebrada', 'fonte', 'reticencias']
  found.sort((a, b) => order.indexOf(a.tipo) - order.indexOf(b.tipo))

  return {
    largura: width,
    altura: document.documentElement.scrollHeight,
    problemas: found.slice(0, LIMIT),
    total: found.length,
  }
}
