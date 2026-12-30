(() => {
  const SPEAKS = /^(a|button|input|select|textarea|label|img|svg|video|canvas|h[1-6]|p|li|th|td|figure)$/
  const MOST = 8

  const scrolls = (el) => {
    const style = getComputedStyle(el)
    const more = el.scrollHeight > el.clientHeight + 1 || el.scrollWidth > el.clientWidth + 1
    return more && /(auto|scroll)/.test(style.overflowY + style.overflowX)
  }
  let kept = null
  const main = () => {
    const page = document.scrollingElement ?? document.documentElement
    if (page.scrollHeight > page.clientHeight + 1) return null
    if (kept?.isConnected && scrolls(kept)) return kept
    let most = 0
    kept = null
    for (const el of document.body?.querySelectorAll('*') ?? []) {
      const area = el.clientWidth * el.clientHeight
      if (area > most && scrolls(el)) {
        most = area
        kept = el
      }
    }
    return kept
  }
  const offset = () => {
    const el = main()
    return el ? { x: el.scrollLeft, y: el.scrollTop } : { x: scrollX, y: scrollY }
  }
  const tell = () => window.__mochaScroll?.(JSON.stringify(offset()))
  addEventListener('load', tell)
  addEventListener('resize', tell)
  document.addEventListener('scroll', tell, { capture: true, passive: true })

  const text = (el) =>
    (el.innerText || el.getAttribute('aria-label') || el.getAttribute('alt') || el.getAttribute('placeholder') || '')
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, 80)
  const brief = (el) => ({ tag: el.tagName.toLowerCase(), classes: [...el.classList], text: text(el) })
  const selector = (el) => {
    const parts = []
    for (let node = el; node && node !== document.body && node !== document.documentElement && parts.length < 4; node = node.parentElement) {
      const classes = [...node.classList].slice(0, 2).map((name) => '.' + name).join('')
      parts.unshift(node.tagName.toLowerCase() + (node.id ? '#' + node.id : '') + classes)
    }
    return parts.join(' > ') || 'body'
  }
  const still = (el) => {
    const panel = main()
    if (panel && !panel.contains(el)) return true
    for (let node = el; node && node !== document.body; node = node.parentElement) {
      if (/fixed|sticky/.test(getComputedStyle(node).position)) return true
    }
    return false
  }

  const measure = (x, y, width, height) => {
    const whole = width * height
    const shared = (box) =>
      Math.max(0, Math.min(box.right, x + width) - Math.max(box.left, x)) *
      Math.max(0, Math.min(box.bottom, y + height) - Math.max(box.top, y))
    const under = document.elementsFromPoint(x + width / 2, y + height / 2)
    const holder = under.find((el) => shared(el.getBoundingClientRect()) >= 0.85 * whole) ?? document.body
    const inside = []
    const visit = (parent) => {
      for (const el of parent.children) {
        if (inside.length >= MOST) return
        const box = el.getBoundingClientRect()
        const part = shared(box)
        if (!box.width && !box.height) visit(el)
        else if (part) {
          const speaks = el.classList.length > 0 || SPEAKS.test(el.tagName.toLowerCase())
          if (speaks && (part >= 0.6 * box.width * box.height || part >= 0.5 * whole)) inside.push(el)
          else visit(el)
        }
      }
    }
    visit(holder)
    const fixed = still(holder)
    const from = fixed ? { x: 0, y: 0 } : offset()
    const round = Math.round
    return {
      area: { x: round(x + from.x), y: round(y + from.y), width: round(width), height: round(height), ...(fixed ? { fixed } : {}) },
      target: { selector: selector(holder), text: text(holder), elements: inside.map(brief) },
    }
  }

  const reveal = (x, y, height) => {
    const from = offset()
    const tall = main()?.clientHeight ?? innerHeight
    if (y >= from.y && y + height <= from.y + tall) return
    ;(main() ?? window).scrollTo({ left: Math.max(0, x - 40), top: Math.max(0, y - 80), behavior: 'instant' })
  }

  const draw = window.requestAnimationFrame.bind(window)
  const drop = window.cancelAnimationFrame.bind(window)
  let resting = false
  let halted = []
  let queued = new Map()
  let ticket = -1
  window.requestAnimationFrame = (run) => {
    if (!resting) return draw(run)
    queued.set(ticket, run)
    return ticket--
  }
  window.cancelAnimationFrame = (id) => (queued.delete(id) ? undefined : drop(id))
  const drawings = () => document.querySelectorAll('svg')
  const rest = () => {
    if (resting) return
    resting = true
    halted = document.getAnimations().filter((one) => one.playState === 'running')
    for (const one of halted) one.pause()
    for (const svg of drawings()) svg.pauseAnimations()
  }
  const wake = () => {
    if (!resting) return
    resting = false
    for (const one of halted) one.play()
    for (const svg of drawings()) svg.unpauseAnimations()
    const waiting = [...queued.values()]
    queued = new Map()
    for (const run of waiting) draw(run)
  }

  window.__mochaReview = { measure, reveal, offset, rest, wake }
})()
