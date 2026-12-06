import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { Check, RotateCcw, Trash2 } from 'lucide-react'
import { toast } from 'sonner'
import type { Comment, Device } from '@mocha/core'
import { Button } from '@/components/ui/button'
import { Kbd } from '@/components/ui/kbd'
import { Tip } from '@/components/ui/tooltip'
import { cn } from '@/lib/cn'
import { timeAgo } from '@/lib/time'
import { keys, queryClient, vault } from '@/lib/vault'

/*
 * Revisao: arrastar sobre a tela marca uma area; o comentario guarda a area em
 * px do documento da tela e o que esta sob ela, para o agente achar o ponto no
 * HTML. O app nao le o iframe (origem propria): quem mede e o `revisao.js`
 * injetado na tela, por postMessage.
 */

type Area = Comment['area']
type Target = NonNullable<Comment['target']>
type AreaReply = {
  x: number
  y: number
  w: number
  h: number
  fixo: boolean
  seletor: string
  texto: string
  elementos: Target['elements']
}
type Box = { left: number; top: number; width: number; height: number; scale: number }

const DEVICE_LABEL: Record<Device, string> = { desktop: 'desktop', tablet: 'tablet', mobile: 'celular' }
const COMPOSER_W = 288

const refresh = (slug: string) => queryClient.invalidateQueries({ queryKey: keys.idea(slug) })

/** Onde o iframe esta dentro da camada e quanto ele foi reduzido para caber. */
function useFrameBox(frame: HTMLIFrameElement | null, host: React.RefObject<HTMLDivElement | null>) {
  const [box, setBox] = useState<Box>({ left: 0, top: 0, width: 0, height: 0, scale: 1 })
  useLayoutEffect(() => {
    const parent = host.current
    if (!frame || !parent) return
    const measure = () => {
      if (!frame.offsetWidth) return
      const a = frame.getBoundingClientRect()
      const b = parent.getBoundingClientRect()
      setBox({ left: a.left - b.left, top: a.top - b.top, width: a.width, height: a.height, scale: a.width / frame.offsetWidth })
    }
    measure()
    const resize = new ResizeObserver(measure)
    resize.observe(parent)
    resize.observe(frame)
    // O FramePreview posiciona o iframe pelo `style` (escala, margens).
    const restyle = new MutationObserver(measure)
    restyle.observe(frame, { attributes: true, attributeFilter: ['style'] })
    // Celular em tamanho real: o iframe rola dentro do FramePreview.
    const scroller = frame.parentElement
    scroller?.addEventListener('scroll', measure, { passive: true })
    return () => {
      resize.disconnect()
      restyle.disconnect()
      scroller?.removeEventListener('scroll', measure)
    }
  }, [frame, host])
  return box
}

export function ReviewLayer({
  slug,
  version,
  screen,
  device,
  frame,
  comments,
  selected,
  onSelect,
}: {
  slug: string
  version: number
  screen: string
  device: Device
  frame: HTMLIFrameElement | null
  /** Todos os da versao: o numero de cada um e a posicao na lista. */
  comments: Comment[]
  selected: string | null
  onSelect: (id: string | null) => void
}) {
  const host = useRef<HTMLDivElement>(null)
  const box = useFrameBox(frame, host)
  const [scroll, setScroll] = useState({ x: 0, y: 0 })
  const [drag, setDrag] = useState<{ x0: number; y0: number; x1: number; y1: number; done?: boolean } | null>(null)
  const [draft, setDraft] = useState<{ area: Area; target?: Target } | null>(null)
  const replies = useRef(new Map<string, (r: AreaReply) => void>())
  const view = useRef({ box, scroll })
  view.current = { box, scroll }
  // Comentario para mostrar quando a tela terminar de carregar.
  const pending = useRef<Area | null>(null)

  const post = useCallback((message: object) => frame?.contentWindow?.postMessage(message, '*'), [frame])

  // Rola so se a area nao estiver a vista.
  const reveal = useCallback(
    (a: Area) => {
      const { box, scroll } = view.current
      const h = box.height / box.scale
      if (a.fixed || (a.y >= scroll.y && a.y + a.height <= scroll.y + h)) return
      post({ revisao: 'rolarPara', x: Math.max(0, a.x - 40), y: Math.max(0, a.y - 80) })
    },
    [post],
  )

  useEffect(() => {
    setScroll({ x: 0, y: 0 })
    setDraft(null)
    const onMessage = (e: MessageEvent) => {
      const d = e.data
      if (!frame || e.source !== frame.contentWindow || !d || typeof d.revisao !== 'string') return
      if (d.revisao === 'rolagem') {
        view.current.scroll = { x: d.x, y: d.y }
        setScroll({ x: d.x, y: d.y })
        if (pending.current) reveal(pending.current)
        pending.current = null
      }
      if (d.revisao === 'area') replies.current.get(d.id)?.(d)
    }
    window.addEventListener('message', onMessage)
    return () => window.removeEventListener('message', onMessage)
  }, [frame, reveal])

  // Escolheu um comentario desta tela: leva ate ele, agora ou quando carregar.
  // Depende so do id: reler os comentarios nao rola a tela de novo.
  const chosen = comments.find((c) => c.id === selected && c.screen === screen && c.device === device)
  const chosenArea = useRef(chosen?.area)
  chosenArea.current = chosen?.area
  useEffect(() => {
    const area = chosenArea.current
    if (!area) return
    pending.current = area
    reveal(area)
  }, [chosen?.id, frame, reveal])

  /** Ponteiro em px da camada, preso a caixa do iframe. */
  const local = (e: React.PointerEvent) => {
    const b = host.current!.getBoundingClientRect()
    return {
      x: Math.min(Math.max(e.clientX - b.left, box.left), box.left + box.width),
      y: Math.min(Math.max(e.clientY - b.top, box.top), box.top + box.height),
    }
  }

  const measure = async (r: { x: number; y: number; w: number; h: number }) => {
    // Px da camada -> px da janela da tela.
    const v = { x: (r.x - box.left) / box.scale, y: (r.y - box.top) / box.scale, w: r.w / box.scale, h: r.h / box.scale }
    const id = Math.random().toString(36).slice(2)
    const reply = await new Promise<AreaReply | null>((resolve) => {
      replies.current.set(id, resolve)
      post({ revisao: 'area', id, ...v })
      setTimeout(() => resolve(null), 600)
    })
    replies.current.delete(id)
    // Sem resposta (tela sem o script): a area pela rolagem que se conhece.
    const area = reply
      ? { x: reply.x, y: reply.y, width: reply.w, height: reply.h }
      : { x: v.x + scroll.x, y: v.y + scroll.y, width: v.w, height: v.h }
    setDrag(null)
    setDraft({
      area: {
        x: Math.round(area.x),
        y: Math.round(area.y),
        width: Math.round(area.width),
        height: Math.round(area.height),
        ...(reply?.fixo ? { fixed: true } : {}),
      },
      target: reply ? { selector: reply.seletor, text: reply.texto, elements: reply.elementos } : undefined,
    })
  }

  const save = async (text: string) => {
    if (!draft || !text.trim()) return
    try {
      await vault.addComment(slug, version, { screen, device, area: draft.area, text: text.trim(), target: draft.target })
      setDraft(null)
      await refresh(slug)
    } catch (err) {
      toast.error('Não deu para salvar o comentário', { description: String(err) })
    }
  }

  /** Area do documento -> px da caixa do iframe, com a rolagem atual. */
  const toBox = (a: Area) => ({
    left: (a.x - (a.fixed ? 0 : scroll.x)) * box.scale,
    top: (a.y - (a.fixed ? 0 : scroll.y)) * box.scale,
    width: a.width * box.scale,
    height: a.height * box.scale,
  })
  const here = comments.filter((c) => !c.resolvedAt && c.screen === screen && c.device === device)
  const dragRect = drag && {
    x: Math.min(drag.x0, drag.x1),
    y: Math.min(drag.y0, drag.y1),
    w: Math.abs(drag.x1 - drag.x0),
    h: Math.abs(drag.y1 - drag.y0),
  }
  const draftBox = draft && toBox(draft.area)

  return (
    <div ref={host} className="pointer-events-none absolute inset-0 z-10 overflow-hidden">
      <div
        className="pointer-events-auto absolute cursor-crosshair overflow-hidden"
        style={{ left: box.left, top: box.top, width: box.width, height: box.height }}
        onPointerDown={(e) => {
          if (draft || drag || e.button !== 0) return
          e.currentTarget.setPointerCapture(e.pointerId)
          const p = local(e)
          setDrag({ x0: p.x, y0: p.y, x1: p.x, y1: p.y })
        }}
        onPointerMove={(e) => {
          if (!drag || drag.done) return
          const p = local(e)
          setDrag({ ...drag, x1: p.x, y1: p.y })
        }}
        onPointerUp={() => {
          if (!drag || !dragRect || drag.done) return
          if (dragRect.w < 8 || dragRect.h < 8) return setDrag(null)
          setDrag({ ...drag, done: true })
          void measure(dragRect)
        }}
        onWheel={(e) => {
          // Rola o que estiver sob o ponteiro na tela: a pagina ou um painel.
          const b = e.currentTarget.getBoundingClientRect()
          post({ revisao: 'rolar', x: (e.clientX - b.left) / box.scale, y: (e.clientY - b.top) / box.scale, dy: e.deltaY / box.scale })
        }}
      >
        {here.map((c) => {
          const n = comments.indexOf(c) + 1
          const r = toBox(c.area)
          return (
            <button
              key={c.id}
              onPointerDown={(e) => e.stopPropagation()}
              onClick={() => onSelect(c.id === selected ? null : c.id)}
              className={cn(
                'absolute cursor-pointer rounded-[3px] border-2 transition-colors',
                c.id === selected ? 'border-accent bg-accent/15' : 'border-accent/60 bg-accent-wash hover:border-accent',
              )}
              style={r}
              aria-label={`Comentário ${n}: ${c.text}`}
              title={c.text}
            >
              {/* Na borda da tela o numero entra na area, senao some cortado. */}
              <span
                style={{ top: r.top < 10 ? 2 : -10, left: r.left < 10 ? 2 : -10 }}
                className="absolute flex size-5 items-center justify-center rounded-full bg-accent font-mono text-[10.5px] font-semibold text-accent-fg shadow shadow-black/40">
                {n}
              </span>
            </button>
          )
        })}
        {dragRect && (
          <div
            className="pointer-events-none absolute rounded-[3px] border-2 border-dashed border-accent bg-accent/10"
            style={{ left: dragRect.x - box.left, top: dragRect.y - box.top, width: dragRect.w, height: dragRect.h }}
          />
        )}
        {draftBox && (
          <div className="pointer-events-none absolute rounded-[3px] border-2 border-dashed border-accent bg-accent/10" style={draftBox} />
        )}
      </div>
      {draft && draftBox && host.current && (
        <Composer
          anchor={{ x: box.left + draftBox.left, y: box.top + draftBox.top, w: draftBox.width, h: draftBox.height }}
          bounds={{ w: host.current.clientWidth, h: host.current.clientHeight }}
          target={draft.target}
          onCancel={() => setDraft(null)}
          onSave={save}
        />
      )}
    </div>
  )
}

function Composer({
  anchor,
  bounds,
  target,
  onCancel,
  onSave,
}: {
  anchor: { x: number; y: number; w: number; h: number }
  bounds: { w: number; h: number }
  target?: Target
  onCancel: () => void
  onSave: (text: string) => void
}) {
  const [text, setText] = useState('')
  const below = anchor.y + anchor.h + 190 < bounds.h
  const left = Math.min(Math.max(8, anchor.x), bounds.w - COMPOSER_W - 8)
  const place = below
    ? { top: Math.max(8, anchor.y + anchor.h + 8) }
    : { bottom: Math.max(8, bounds.h - Math.max(0, anchor.y) + 8) }
  return (
    <div
      className="pointer-events-auto absolute z-20 rounded-lg border border-line-strong bg-raised p-3 shadow-xl shadow-black/40"
      style={{ left, width: COMPOSER_W, ...place }}
    >
      {target && (
        <p className="mb-2 truncate font-mono text-[10.5px] text-faint" title={target.selector}>
          {target.selector}
        </p>
      )}
      <textarea
        autoFocus
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Escape') onCancel()
          if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) onSave(text)
        }}
        placeholder="O que corrigir aqui?"
        rows={3}
        className="w-full resize-none rounded-md border border-line bg-bg px-2.5 py-2 text-[13px] leading-relaxed text-fg outline-none placeholder:text-faint focus:border-accent/70"
      />
      <div className="mt-2 flex items-center justify-between">
        <span className="flex items-center gap-1 text-[11px] text-faint">
          <Kbd>Ctrl</Kbd>
          <Kbd>Enter</Kbd>
        </span>
        <div className="flex gap-1.5">
          <Button variant="ghost" size="sm" onClick={onCancel}>
            Cancelar
          </Button>
          <Button variant="primary" size="sm" disabled={!text.trim()} onClick={() => onSave(text)}>
            Comentar
          </Button>
        </div>
      </div>
    </div>
  )
}

/** Os comentarios da versao, a tela aberta primeiro; os resolvidos no fim de cada tela. */
export function CommentsPanel({
  slug,
  version,
  comments,
  screens,
  screen,
  selected,
  onGo,
}: {
  slug: string
  version: number
  comments: Comment[]
  screens: { file: string; title: string }[]
  screen: string
  selected: string | null
  onGo: (c: Comment) => void
}) {
  const open = comments.filter((c) => !c.resolvedAt).length
  const files = [screen, ...screens.map((s) => s.file).filter((f) => f !== screen)]
  // Comentario de uma tela que sumiu ainda aparece, no fim.
  for (const c of comments) if (!files.includes(c.screen)) files.push(c.screen)
  const groups = files
    .map((file) => ({
      file,
      title: screens.find((s) => s.file === file)?.title ?? file,
      items: comments.filter((c) => c.screen === file).sort((a, b) => Number(!!a.resolvedAt) - Number(!!b.resolvedAt)),
    }))
    .filter((g) => g.items.length)

  const resolve = async (c: Comment) => {
    await vault.resolveComment(slug, version, c.id, !c.resolvedAt)
    await refresh(slug)
  }
  const remove = async (c: Comment) => {
    await vault.deleteComment(slug, version, c.id)
    await refresh(slug)
    toast('Comentário excluído')
  }

  return (
    <aside className="flex w-72 shrink-0 flex-col overflow-hidden rounded-lg border border-line bg-panel">
      <div className="flex h-10 shrink-0 items-center justify-between border-b border-line px-3">
        <span className="text-[11px] font-medium tracking-[0.08em] text-faint uppercase">Comentários</span>
        <span className="font-mono text-[11px] text-faint">{open ? `${open} abertos` : ''}</span>
      </div>
      <div className="flex-1 overflow-y-auto p-2">
        {!groups.length && (
          <p className="px-2 py-3 text-[12.5px] leading-relaxed text-muted">
            Arraste sobre a tela para marcar uma área e escrever o que corrigir. O agente lê pelo MCP, junto com o que
            está sob a área.
          </p>
        )}
        {groups.map((g) => (
          <section key={g.file} className="mb-3">
            <h4 className="truncate px-2 pt-1 pb-1.5 text-[11.5px] text-faint">{g.title}</h4>
            {g.items.map((c) => (
              <div
                key={c.id}
                className={cn(
                  'group relative mb-0.5 rounded-md transition-colors',
                  c.id === selected ? 'bg-hover' : 'hover:bg-raised',
                )}
              >
                <button onClick={() => onGo(c)} className="flex w-full gap-2.5 p-2 pr-14 text-left">
                  <span
                    className={cn(
                      'mt-px flex size-5 shrink-0 items-center justify-center rounded-full font-mono text-[10.5px] font-semibold',
                      c.resolvedAt ? 'bg-hover text-faint' : 'bg-accent text-accent-fg',
                    )}
                  >
                    {comments.indexOf(c) + 1}
                  </span>
                  <span className="min-w-0 flex-1">
                    <span
                      className={cn(
                        'block text-[12.5px] leading-snug break-words whitespace-pre-wrap',
                        c.resolvedAt ? 'text-faint line-through' : 'text-soft',
                      )}
                    >
                      {c.text}
                    </span>
                    <span className="mt-1 block text-[11px] text-faint">
                      {DEVICE_LABEL[c.device]} · {timeAgo(c.createdAt)}
                      {c.resolvedAt && ' · resolvido'}
                    </span>
                    {c.answer && (
                      <span className="mt-1.5 block border-l-2 border-line-strong pl-2 text-[11.5px] leading-snug text-muted">
                        {c.answer}
                      </span>
                    )}
                  </span>
                </button>
                <div className="absolute top-1.5 right-1.5 flex gap-0.5 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100">
                  <Tip label={c.resolvedAt ? 'Reabrir' : 'Resolver'}>
                    <Button variant="ghost" size="icon-sm" onClick={() => resolve(c)} aria-label={c.resolvedAt ? 'Reabrir' : 'Resolver'}>
                      {c.resolvedAt ? <RotateCcw /> : <Check />}
                    </Button>
                  </Tip>
                  <Tip label="Excluir">
                    <Button variant="ghost" size="icon-sm" onClick={() => remove(c)} aria-label="Excluir">
                      <Trash2 />
                    </Button>
                  </Tip>
                </div>
              </div>
            ))}
          </section>
        ))}
      </div>
    </aside>
  )
}
