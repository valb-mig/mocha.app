import { useEffect, useRef, useState, type ReactNode } from 'react'
import { cn } from '@/lib/cn'

/**
 * Fileira que rola para o lado sem barra (`no-scrollbar`): a roda do mouse
 * rola na horizontal e a borda esmaece quando ha mais. O item com
 * `data-active="true"` fica sempre a vista.
 */
export function ScrollRow({ children, active, className }: { children: ReactNode; active?: string; className?: string }) {
  const ref = useRef<HTMLDivElement>(null)
  const [edges, setEdges] = useState({ start: false, end: false })

  const update = () => {
    const el = ref.current
    if (!el) return
    const start = el.scrollLeft > 1
    const end = el.scrollLeft + el.clientWidth < el.scrollWidth - 1
    setEdges((e) => (e.start === start && e.end === end ? e : { start, end }))
  }
  // Os filhos mudam a largura sem mudar o tamanho da fileira: confere a cada render.
  useEffect(update)

  useEffect(() => {
    const el = ref.current
    if (!el) return
    const wheel = (e: WheelEvent) => {
      if (Math.abs(e.deltaY) <= Math.abs(e.deltaX) || el.scrollWidth <= el.clientWidth) return
      e.preventDefault()
      el.scrollLeft += e.deltaY
    }
    const observer = new ResizeObserver(update)
    observer.observe(el)
    el.addEventListener('scroll', update, { passive: true })
    el.addEventListener('wheel', wheel, { passive: false })
    return () => {
      observer.disconnect()
      el.removeEventListener('scroll', update)
      el.removeEventListener('wheel', wheel)
    }
  }, [])

  useEffect(() => {
    ref.current?.querySelector('[data-active="true"]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [active])

  return (
    <div className={cn('relative min-w-0', className)}>
      {/* pb-2/-mb-2: se a barra sobreposta aparecer mesmo assim, ela cai na folga, nao no texto. */}
      <div ref={ref} className="no-scrollbar -mb-2 flex gap-1 overflow-x-auto pb-2">
        {children}
      </div>
      <div
        className={cn(
          'pointer-events-none absolute inset-y-0 left-0 w-8 bg-linear-to-r from-panel to-transparent transition-opacity duration-150',
          edges.start ? 'opacity-100' : 'opacity-0',
        )}
      />
      <div
        className={cn(
          'pointer-events-none absolute inset-y-0 right-0 w-8 bg-linear-to-l from-panel to-transparent transition-opacity duration-150',
          edges.end ? 'opacity-100' : 'opacity-0',
        )}
      />
    </div>
  )
}
