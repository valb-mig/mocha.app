import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { backend } from '@/lib/backend'
import { cn } from '@/lib/cn'
import { devices, type Device } from '@/lib/device'
import { Skeleton } from './ui/skeleton'

type Mode = 'thumb' | 'fit' | 'actual'

const GAP = 16

function useSize<T extends HTMLElement>() {
  const ref = useRef<T>(null)
  const [size, setSize] = useState({ w: 0, h: 0 })
  useLayoutEffect(() => {
    const el = ref.current
    if (!el) return
    const ro = new ResizeObserver(([e]) => {
      if (e) setSize({ w: e.contentRect.width, h: e.contentRect.height })
    })
    ro.observe(el)
    return () => ro.disconnect()
  }, [])
  return [ref, size] as const
}

function useVisible(ref: React.RefObject<HTMLElement | null>) {
  const [visible, setVisible] = useState(false)
  useEffect(() => {
    const el = ref.current
    if (!el || visible) return
    const io = new IntersectionObserver(([e]) => e?.isIntersecting && setVisible(true), { rootMargin: '200px' })
    io.observe(el)
    return () => io.disconnect()
  }, [ref, visible])
  return visible
}

function place(mode: Mode, device: Device, box: { w: number; h: number }): React.CSSProperties {
  const { width, height } = devices[device]
  if (mode === 'thumb') return { width, height, transform: `scale(${box.w / width})` }
  if (device === 'desktop') {
    if (mode === 'actual' || box.w >= width) return { width: '100%', height: '100%' }
    const scale = box.w / width
    return { width, height: box.h / scale, transform: `scale(${scale})` }
  }
  const scale = mode === 'fit' ? Math.min(1, (box.w - 2 * GAP) / width, (box.h - 2 * GAP) / height) : 1
  return {
    width,
    height,
    left: Math.max(GAP, (box.w - width * scale) / 2),
    top: Math.max(GAP, (box.h - height * scale) / 2),
    transform: `scale(${scale})`,
  }
}

/**
 * HTML do blend num iframe com origem propria (ver `backend.frameUrl`): o que
 * um agente escrever ali nao alcanca o app nem o Tauri.
 */
export function FramePreview({
  path,
  tick = 0,
  mode,
  device = 'desktop',
  title,
  className,
  onFrame,
}: {
  path: string
  tick?: number
  mode: Mode
  device?: Device
  title?: string
  className?: string
  /** O iframe da tela, para quem desenha por cima (revisao). */
  onFrame?: (frame: HTMLIFrameElement | null) => void
}) {
  const [ref, size] = useSize<HTMLDivElement>()
  const visible = useVisible(ref)
  const [loaded, setLoaded] = useState(false)
  const [hover, setHover] = useState(false)
  const frame = useRef<HTMLIFrameElement>(null)
  const post = () => frame.current?.contentWindow?.postMessage({ mocha: hover ? 'play' : 'pause' }, '*')
  // Estavel: quem desenha por cima recebe o iframe so quando ele troca.
  const attach = useCallback(
    (el: HTMLIFrameElement | null) => {
      frame.current = el
      onFrame?.(el)
    },
    [onFrame],
  )
  const src = `${backend.frameUrl(path)}?t=${tick}${mode === 'thumb' ? '&thumb' : ''}`

  useEffect(() => setLoaded(false), [path])
  useEffect(post, [hover])

  const framed = mode !== 'thumb' && device !== 'desktop'

  return (
    <div
      ref={ref}
      className={cn(
        'relative overflow-hidden',
        mode === 'thumb' && 'aspect-[16/10]',
        framed && mode === 'actual' && 'overflow-auto',
        className,
      )}
    >
      {(mode === 'thumb' ? visible : true) && size.w > 0 && (
        <iframe
          key={path}
          ref={attach}
          src={src}
          title={title ?? path}
          sandbox={backend.frameSandbox}
          tabIndex={mode === 'thumb' ? -1 : 0}
          aria-hidden={mode === 'thumb' || undefined}
          onLoad={() => {
            setLoaded(true)
            post()
          }}
          onMouseEnter={() => setHover(true)}
          onMouseLeave={() => setHover(false)}
          className={cn(
            'absolute top-0 left-0 origin-top-left border-0 bg-white transition-opacity duration-300',
            mode === 'thumb' && 'pointer-events-none',
            framed && 'rounded-[22px] ring-1 ring-line-strong',
            loaded ? 'opacity-100' : 'opacity-0',
          )}
          style={place(mode, device, size)}
        />
      )}
      {!loaded && <Skeleton className={cn('absolute inset-0 rounded-none', mode === 'thumb' && !visible && 'animate-none')} />}
    </div>
  )
}
