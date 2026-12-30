((wanted) => {
  const visible = (el) => el.checkVisibility({ visibilityProperty: true }) && el.getBoundingClientRect().width > 0
  const find = () => {
    try {
      const all = [...document.querySelectorAll(wanted)]
      if (all.length) return all.find(visible) ?? all[0]
    } catch {}
    const same = (text) => text?.replace(/\s+/g, ' ').trim().toLowerCase() === wanted.trim().toLowerCase()
    const all = [...document.body.querySelectorAll('*')].filter((el) => visible(el) && (same(el.innerText) || same(el.getAttribute('aria-label'))))
    return all.at(-1)
  }
  const el = find()
  if (!el) return null
  let r = el.getBoundingClientRect()
  if (r.top < 0 || r.left < 0 || r.bottom > innerHeight || r.right > innerWidth) {
    el.scrollIntoView({ block: 'center', inline: 'center', behavior: 'instant' })
    r = el.getBoundingClientRect()
  }
  window.__alvo = el
  return { x: r.x + r.width / 2, y: r.y + r.height / 2, left: Math.round(r.x), top: Math.round(r.y) }
})
