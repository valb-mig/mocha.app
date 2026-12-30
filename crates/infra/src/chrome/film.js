(() => {
  const { kept, drawn } = window.__mocha
  const CLOCK = ['offset', 'easing', 'composite', 'computedOffset']
  const LONGEST = 10000
  const label = (el) => {
    if (!el) return ''
    const name = el.tagName.toLowerCase() + (el.id ? '#' + el.id : '') + [...el.classList].slice(0, 2).map((c) => '.' + c).join('')
    return name
  }
  const seen = [...kept].map(([animation, start]) => {
    const effect = animation.effect
    const time = effect.getComputedTiming()
    const forever = time.iterations === Infinity
    const span = time.delay + time.duration * (forever ? 1 : time.iterations) + time.endDelay
    const frames = effect.getKeyframes()
    return {
      animation,
      start,
      span,
      told: {
        onde: label(effect.target) + (effect.pseudoElement ?? ''),
        nome: animation.animationName ?? (animation.transitionProperty ? 'transition' : 'script'),
        muda: [...new Set(frames.flatMap(Object.keys))].filter((key) => !CLOCK.includes(key)),
        comeca: Math.round(start + time.delay),
        duracao: Math.round(time.duration),
        curva: animation.animationName ? (frames[0]?.easing ?? 'linear') : time.easing,
        repete: forever ? 'sem parar' : time.iterations,
      },
    }
  })
  const svgs = drawn()
  const length = (value) => (value?.endsWith('ms') ? parseFloat(value) : parseFloat(value) * 1000) || 0
  const smil = svgs.map((svg) => Math.max(...[...svg.querySelectorAll('[dur]')].map((el) => length(el.getAttribute('begin')) + length(el.getAttribute('dur')))))
  const total = Math.min(LONGEST, Math.max(0, ...seen.map((one) => one.start + one.span), ...smil))
  const targets = [...new Set([...seen.map((one) => one.animation.effect.target), ...svgs])].filter(Boolean)
  window.__mocha.seek = (time) => {
    for (const one of seen) one.animation.currentTime = Math.max(0, time - one.start)
    for (const svg of svgs) svg.setCurrentTime(time / 1000)
  }
  let area = null
  for (let step = 0; step <= 6; step++) {
    window.__mocha.seek((total * step) / 6)
    for (const el of targets) {
      const r = el.getBoundingClientRect()
      if (!r.width || !r.height) continue
      area = area
        ? { left: Math.min(area.left, r.left), top: Math.min(area.top, r.top), right: Math.max(area.right, r.right), bottom: Math.max(area.bottom, r.bottom) }
        : { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
    }
  }
  const whole = new Map()
  for (const { animation, told } of seen) {
    const { muda, ...rest } = told
    const known = whole.get(animation.effect.target)?.find((one) => one.key === JSON.stringify(rest))
    if (known) known.told.muda = [...new Set([...known.told.muda, ...muda])]
    else whole.set(animation.effect.target, [...(whole.get(animation.effect.target) ?? []), { key: JSON.stringify(rest), told }])
  }
  const groups = new Map()
  for (const { told } of [...whole.values()].flat().sort((a, b) => a.told.comeca - b.told.comeca)) {
    const { comeca, ...same } = told
    const key = JSON.stringify(same)
    const group = groups.get(key)
    if (group) {
      group.vezes = (group.vezes ?? 1) + 1
      group.ultima_comeca = comeca
    } else groups.set(key, told)
  }
  return { total: Math.round(total), area, animacoes: [...groups.values()], ...(svgs.length ? { svgs_animados: svgs.map(label) } : {}) }
})()
