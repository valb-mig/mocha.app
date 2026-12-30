;(() => {
  const root = document.documentElement
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  const OUT = [0.2, 0.8, 0.2, 1]
  const IN = [0.4, 0, 1, 1]
  const LOOK = document.createElement('style')
  LOOK.textContent = `
    :where([data-ordenar] > *) { cursor: grab; touch-action: none; user-select: none; }
    :where(.mocha-vao) { opacity: 0.3; }
    :where(.mocha-levado) { cursor: grabbing; }
    :where([data-gaveta]) { margin: 0; max-width: none; max-height: none; }
    :where([data-gaveta='direita']) { inset: 0 0 0 auto; height: 100dvh; }
    :where([data-gaveta='esquerda']) { inset: 0 auto 0 0; height: 100dvh; }
    :where([data-gaveta='baixo']) { inset: auto 0 0 0; width: 100dvw; }
    [data-entrada]:not([data-pronta]) > * { opacity: 0; }`
  document.head.append(LOOK)

  const token = (name) => getComputedStyle(root).getPropertyValue(name).trim()
  const seconds = (name, fallback) => {
    if (calm.matches) return 0
    const value = token(`--duration-${name}`)
    const number = parseFloat(value)
    if (!number) return fallback
    return value.endsWith('ms') ? number / 1000 : number
  }
  const curve = (name, fallback) => {
    const numbers = token(`--ease-${name}`).match(/-?[\d.]+/g)?.map(Number)
    return numbers?.length === 4 ? numbers : fallback
  }
  const enter = (el, from) => {
    const to = Object.fromEntries(Object.entries(from).map(([key, value]) => [key, [value, key === 'opacity' ? 1 : 'none']]))
    return Motion.animate(el, to, { duration: seconds('media', 0.22), ease: curve('entra', OUT) })
  }
  const leave = async (el, from) => {
    const to = Object.fromEntries(Object.entries(from).map(([key, value]) => [key, [key === 'opacity' ? 1 : 'none', value]]))
    const moving = Motion.animate(el, to, { duration: seconds('rapida', 0.14), ease: curve('sai', IN) })
    await moving.finished
    moving.cancel()
  }
  const tell = (el, name, detail) => el.dispatchEvent(new CustomEvent(name, { bubbles: true, detail }))

  const SLIDES = { direita: 'translateX(100%)', esquerda: 'translateX(-100%)', baixo: 'translateY(100%)' }
  const pose = (el) => {
    const slide = SLIDES[el.dataset.gaveta]
    if (slide) return { transform: slide }
    if (el.matches('dialog')) return { opacity: 0, transform: 'translateY(12px) scale(0.98)' }
    return { opacity: 0, transform: 'translateY(-6px) scale(0.98)' }
  }
  const opened = new Map()
  const veil = (el, from, to, time) => {
    if (el.matches('dialog')) el.animate({ opacity: [from, to] }, { duration: time * 1000, pseudoElement: '::backdrop', fill: 'backwards' })
  }
  const open = (el, button) => {
    if (opened.has(el)) return
    opened.set(el, button)
    button?.setAttribute('aria-expanded', 'true')
    if (el.matches('dialog')) el.showModal()
    else {
      el.hidden = false
      el.querySelector('button, a[href], input, [tabindex]')?.focus({ preventScroll: true })
    }
    veil(el, 0, 1, seconds('media', 0.22))
    enter(el, pose(el))
    tell(el, 'abriu')
  }
  const close = async (el) => {
    if (!opened.has(el)) return
    const button = opened.get(el)
    opened.delete(el)
    button?.setAttribute('aria-expanded', 'false')
    veil(el, 1, 0, seconds('rapida', 0.14))
    await leave(el, pose(el))
    if (el.matches('dialog')) el.close()
    else el.hidden = true
    if (!el.matches('dialog') && el.contains(document.activeElement)) button?.focus({ preventScroll: true })
    tell(el, 'fechou')
  }

  const timers = new Map()
  const notify = (el) => {
    clearTimeout(timers.get(el))
    if (el.hidden) {
      el.hidden = false
      el.setAttribute('role', 'status')
      enter(el, { opacity: 0, transform: 'translateY(12px)' })
    }
    const hide = async () => {
      await leave(el, { opacity: 0, transform: 'translateY(12px)' })
      el.hidden = true
    }
    timers.set(el, setTimeout(hide, Number(el.dataset.tempo) || 4000))
  }

  const pick = (tab) => {
    const tabs = [...tab.closest('[data-abas]').querySelectorAll('[data-aba]')]
    for (const one of tabs) {
      const on = one === tab
      one.setAttribute('aria-selected', String(on))
      one.tabIndex = on ? 0 : -1
      const panel = document.querySelector(one.dataset.aba)
      if (!panel) continue
      const news = on && panel.hidden
      panel.hidden = !on
      if (news) enter(panel, { opacity: 0, transform: 'translateY(6px)' })
    }
    tell(tab, 'trocou')
  }

  const move = (item, step) => {
    const other = step < 0 ? item.previousElementSibling : item.nextElementSibling
    if (!other) return
    step < 0 ? other.before(item) : other.after(item)
    item.focus()
    tell(item.parentElement, 'ordenou', { item, de: item.parentElement, para: item.parentElement, posicao: [...item.parentElement.children].indexOf(item) })
  }
  const sort = (list) => {
    if (Sortable.get(list)) return
    for (const item of list.children) if (!item.hasAttribute('tabindex')) item.tabIndex = 0
    Sortable.create(list, {
      group: list.dataset.ordenar || undefined,
      handle: list.dataset.alca,
      animation: seconds('media', 0.22) * 1000,
      easing: `cubic-bezier(${curve('entra', OUT)})`,
      forceFallback: true,
      fallbackOnBody: true,
      fallbackTolerance: 4,
      ghostClass: 'mocha-vao',
      fallbackClass: 'mocha-levado',
      onEnd: ({ item, from, to, newIndex }) => tell(to, 'ordenou', { item, de: from, para: to, posicao: newIndex }),
    })
  }

  const reveal = (group) => {
    const items = [...group.children]
    const from = { opacity: 0, transform: 'translateY(14px)' }
    const show = (list) => {
      const settings = { duration: seconds('lenta', 0.36), ease: curve('entra', OUT), delay: Motion.stagger(calm.matches ? 0 : 0.045) }
      Motion.animate(list, { opacity: [from.opacity, 1], transform: [from.transform, 'none'] }, settings)
    }
    if (group.dataset.entrada === 'rolar') {
      for (const item of items) item.style.opacity = 0
      Motion.inView(items, (item) => {
        item.style.opacity = ''
        show([item])
      }, { amount: 0.2 })
    } else show(items)
    group.dataset.pronta = ''
  }

  const wire = (place = document) => {
    const all = (selector) => [...(place.matches?.(selector) ? [place] : []), ...place.querySelectorAll(selector)]
    all('[data-ordenar]').forEach(sort)
    all('[data-entrada]:not([data-pronta])').forEach(reveal)
    for (const tabs of all('[data-abas]')) {
      tabs.setAttribute('role', 'tablist')
      const list = [...tabs.querySelectorAll('[data-aba]')]
      for (const tab of list) tab.setAttribute('role', 'tab')
      const first = list.find((tab) => tab.getAttribute('aria-selected') === 'true') ?? list[0]
      if (first) pick(first)
    }
    for (const button of all('[data-abre]')) button.setAttribute('aria-expanded', 'false')
  }

  document.addEventListener('click', (event) => {
    const button = event.target.closest('[data-abre], [data-fecha], [data-avisa], [data-aba]')
    for (const el of opened.keys()) {
      const box = el.getBoundingClientRect()
      const out = event.clientX < box.left || event.clientX > box.right || event.clientY < box.top || event.clientY > box.bottom
      const pointed = event.detail > 0
      if (el.matches('dialog') ? pointed && event.target === el && out : !el.contains(event.target) && opened.get(el) !== button) close(el)
    }
    if (!button) return
    const { abre, avisa, aba } = button.dataset
    if (aba) pick(button)
    if (abre) {
      const el = document.querySelector(abre)
      if (el) opened.has(el) ? close(el) : open(el, button)
    }
    if (button.hasAttribute('data-fecha')) {
      const el = [...opened.keys()].findLast((one) => one.contains(button))
      if (el) close(el)
    }
    if (avisa) {
      const el = document.querySelector(avisa)
      if (el) notify(el)
    }
  })
  document.addEventListener('cancel', (event) => {
    if (!opened.has(event.target)) return
    event.preventDefault()
    close(event.target)
  }, true)
  document.addEventListener('keydown', (event) => {
    const step = { ArrowUp: -1, ArrowLeft: -1, ArrowDown: 1, ArrowRight: 1 }[event.key]
    const last = [...opened.keys()].at(-1)
    if (event.key === 'Escape' && last && !last.matches('dialog')) return void close(last)
    if (!step) return
    const item = event.target.closest('[data-ordenar] > *')
    if (event.altKey && item) {
      event.preventDefault()
      return move(item, step)
    }
    const group = event.target.closest('[data-aba]') ? [...event.target.closest('[data-abas]').querySelectorAll('[data-aba]')]
      : last && !last.matches('dialog') && last.contains(event.target) ? [...last.querySelectorAll('button, a[href]')] : null
    if (!group) return
    event.preventDefault()
    const next = group[(group.indexOf(event.target.closest('button, a[href]')) + step + group.length) % group.length]
    next.focus()
    if (next.dataset.aba) pick(next)
  })

  window.mocha = { ligar: wire, abrir: open, fechar: close, avisar: notify, animar: Motion.animate, sequencia: Motion.stagger, mola: Motion.spring, aoVer: Motion.inView }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', () => wire())
  else wire()
})()
