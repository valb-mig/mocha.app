// Injetado nas telas do visor (nao nas miniaturas). Conversa com o app por
// postMessage, chave `revisao`: o app nao le o HTML do blend (origem propria).
// - manda a rolagem da tela, para o app desenhar os comentarios no lugar;
// - rola quando o app pede (roda do mouse no modo de revisao, ir ao comentario);
// - mede uma area: o menor elemento que a cobre e o que ha dentro dela.
(() => {
  const post = (m) => parent.postMessage(m, '*')

  // Quem rola o conteudo: a pagina ou, numa tela de app com paineis, o maior painel rolavel.
  const rolavel = (el) => {
    const s = getComputedStyle(el)
    return /(auto|scroll)/.test(s.overflowY + s.overflowX) && (el.scrollHeight > el.clientHeight + 1 || el.scrollWidth > el.clientWidth + 1)
  }
  let cache = null
  const principal = () => {
    const doc = document.scrollingElement || document.documentElement
    if (doc.scrollHeight > doc.clientHeight + 1) return null
    if (cache && cache.isConnected && rolavel(cache)) return cache
    let maior = 0
    cache = null
    for (const el of document.body.querySelectorAll('*')) {
      const area = el.clientWidth * el.clientHeight
      if (area > maior && rolavel(el)) {
        maior = area
        cache = el
      }
    }
    return cache
  }
  const rolagemDe = (el) => (el ? { x: el.scrollLeft, y: el.scrollTop } : { x: scrollX, y: scrollY })

  const rolagem = () => post({ revisao: 'rolagem', ...rolagemDe(principal()) })
  addEventListener('load', rolagem)
  addEventListener('resize', rolagem)
  // Na captura, pega tambem a rolagem de paineis (scroll nao sobe pela arvore).
  document.addEventListener(
    'scroll',
    (e) => {
      const p = principal()
      if (e.target === document ? !p : e.target === p) rolagem()
    },
    { capture: true, passive: true },
  )

  const texto = (el) =>
    (el.innerText || el.getAttribute('aria-label') || el.getAttribute('alt') || el.getAttribute('placeholder') || '')
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, 80)
  const resumo = (el) => ({ tag: el.tagName.toLowerCase(), classes: [...el.classList], text: texto(el) })
  const seletor = (el) => {
    const partes = []
    for (let n = el; n && n !== document.body && n !== document.documentElement && partes.length < 4; n = n.parentElement) {
      const classes = [...n.classList].slice(0, 2).map((c) => '.' + c).join('')
      partes.unshift(n.tagName.toLowerCase() + (n.id ? '#' + n.id : '') + classes)
    }
    return partes.join(' > ') || 'body'
  }

  // Elemento que diz algo ao agente: um componente (tem classe) ou uma peca de HTML com sentido.
  const SEMANTICO = /^(a|button|input|select|textarea|label|img|svg|video|canvas|h[1-6]|p|li|th|td|figure)$/
  const relevante = (el) => el.classList.length > 0 || SEMANTICO.test(el.tagName.toLowerCase())

  // Fora do que rola: cabecalho fixo, painel lateral. A area fica presa a janela.
  const fixo = (el) => {
    const p = principal()
    if (p && !p.contains(el)) return true
    for (let n = el; n && n !== document.body; n = n.parentElement) {
      if (/fixed|sticky/.test(getComputedStyle(n).position)) return true
    }
    return false
  }

  const medir = (r) => {
    const area = r.w * r.h
    // Px do elemento que caem dentro da area.
    const corte = (b) =>
      Math.max(0, Math.min(b.right, r.x + r.w) - Math.max(b.left, r.x)) *
      Math.max(0, Math.min(b.bottom, r.y + r.h) - Math.max(b.top, r.y))
    // O menor elemento sob o centro que cobre quase toda a area: a mao nao acerta a borda.
    let caixa = document.body
    for (const el of document.elementsFromPoint(r.x + r.w / 2, r.y + r.h / 2)) {
      if (corte(el.getBoundingClientRect()) >= 0.85 * area) {
        caixa = el
        break
      }
    }
    // Dentro dele, o que esta quase inteiro na area ou ocupa boa parte dela; sem descer no que ja entrou.
    const elementos = []
    const visitar = (pai) => {
      for (const el of pai.children) {
        if (elementos.length >= 8) return
        const b = el.getBoundingClientRect()
        if (!b.width && !b.height) {
          visitar(el) // display: contents
          continue
        }
        const c = corte(b)
        if (!c) continue
        if (relevante(el) && (c >= 0.6 * b.width * b.height || c >= 0.5 * area)) elementos.push(el)
        else visitar(el)
      }
    }
    visitar(caixa)
    return { caixa, seletor: seletor(caixa), texto: texto(caixa), elementos: elementos.map(resumo) }
  }

  // A roda rola o painel sob o ponteiro; sem painel, o que rola a tela.
  const rolar = (x, y, dy) => {
    for (let n = document.elementFromPoint(x, y); n && n !== document.body; n = n.parentElement) {
      if (rolavel(n) && n.scrollHeight > n.clientHeight + 1) return n.scrollBy(0, dy)
    }
    ;(principal() || window).scrollBy(0, dy)
  }

  addEventListener('message', (e) => {
    const d = e.data
    if (e.source !== parent || !d || typeof d.revisao !== 'string') return
    if (d.revisao === 'rolar') rolar(d.x, d.y, d.dy)
    if (d.revisao === 'rolarPara') (principal() || window).scrollTo({ left: d.x, top: d.y, behavior: 'smooth' })
    if (d.revisao === 'area') {
      const { caixa, ...m } = medir(d)
      const preso = fixo(caixa)
      const s = preso ? { x: 0, y: 0 } : rolagemDe(principal())
      post({ revisao: 'area', id: d.id, x: d.x + s.x, y: d.y + s.y, w: d.w, h: d.h, fixo: preso, ...m })
    }
  })
})()
