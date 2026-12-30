(() => {
  const kept = new Map()
  const old = new Set()
  let held = false
  let zero = 0
  const look = () => {
    if (held) {
      for (const animation of document.getAnimations()) {
        if (kept.has(animation) || old.has(animation)) continue
        animation.pause()
        const now = performance.now()
        if (!kept.size) zero = now
        kept.set(animation, now - zero < 40 ? 0 : Math.round(now - zero))
      }
    }
    requestAnimationFrame(look)
  }
  const drawn = () => [...document.querySelectorAll('svg')].filter((svg) => svg.querySelector('animate, animateTransform, animateMotion, set'))
  window.__mocha = {
    hold(fresh) {
      if (fresh) {
        for (const animation of document.getAnimations()) {
          old.add(animation)
          animation.pause()
        }
      }
      held = true
      for (const svg of drawn()) svg.pauseAnimations()
    },
    kept,
    drawn,
  }
  requestAnimationFrame(look)
})()
