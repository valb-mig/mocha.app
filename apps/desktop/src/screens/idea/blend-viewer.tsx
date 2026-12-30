import { useEffect, useRef, useState } from 'react'
import {
  ArrowLeft,
  ChevronDown,
  FolderOpen,
  Maximize2,
  MessageSquarePlus,
  Minimize2,
  Monitor,
  PanelLeft,
  Scan,
  Smartphone,
  Square,
  Tablet,
} from 'lucide-react'
import { motion } from 'motion/react'
import { toast } from 'sonner'
import type { BlendVersion, ScreenStatus } from '@mocha/core'
import { FramePreview } from '@/components/frame-preview'
import { Button } from '@/components/ui/button'
import { Menu, MenuItem } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Tip } from '@/components/ui/tooltip'
import { backend } from '@/lib/backend'
import { cn } from '@/lib/cn'
import type { Device } from '@/lib/device'
import { useIdeaUi, useNav, type BlendTab, type OpenBlend } from '@/lib/nav'
import { timeAgo } from '@/lib/time'
import { keys, queryClient, useBlendTick, useBlends, useCoherence, useComments, useIdea, useScreenTick, vault } from '@/lib/vault'
import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import { AssetsTab, FontsTab, IconsTab, NotesTab, PaletteTab, TokensTab } from './blend-tabs'
import { ComponentsTab, IssuesButton } from './components-tab'
import { CommentsPanel, ReviewLayer } from './review'
import { ScreenList } from './screen-list'

const TABS: { id: BlendTab; label: string }[] = [
  { id: 'screens', label: 'Telas' },
  { id: 'components', label: 'Componentes' },
  { id: 'palette', label: 'Paleta' },
  { id: 'fonts', label: 'Fontes' },
  { id: 'icons', label: 'Ícones' },
  { id: 'tokens', label: 'Tokens' },
  { id: 'assets', label: 'Assets' },
  { id: 'notes', label: 'Notas' },
]

const DEVICES: { id: Device; label: string; icon: React.ReactNode }[] = [
  { id: 'desktop', label: 'Desktop', icon: <Monitor /> },
  { id: 'tablet', label: 'Tablet', icon: <Tablet /> },
  { id: 'mobile', label: 'Celular', icon: <Smartphone /> },
]

/** Encaixar (escala a tela de 1440px para caber) ou 1:1. Vale para o app todo. */
const useZoom = create<{ fit: boolean; toggle(): void }>()(
  persist((set) => ({ fit: true, toggle: () => set((s) => ({ fit: !s.fit })) }), { name: 'mocha:zoom' }),
)

export function BlendViewer({
  slug,
  open,
  expanded,
  onChange,
  onClose,
  onToggleExpand,
}: {
  slug: string
  open: OpenBlend
  expanded: boolean
  onChange: (open: OpenBlend) => void
  onClose: () => void
  onToggleExpand: () => void
}) {
  const { data: blends, isPending } = useBlends(slug)
  const latest = blends?.[0]?.version
  const blend = blends?.find((b) => b.version === open.version) ?? blends?.[0]
  const screen =
    blend?.screens.find((s) => s.file === open.screen) ??
    blend?.screens.find((s) => s.status !== 'discarded') ??
    blend?.screens[0]
  const tick = useBlendTick(slug, blend?.version ?? 0)
  const screenTick = useScreenTick(screen?.path ?? '')
  const { data: issues = [] } = useCoherence(slug, blend?.version ?? 0)
  const { fit, toggle } = useZoom()
  // Peca unica: as telas sao pranchas, sem dispositivo.
  const piece = useIdea(slug).data?.kind === 'piece'
  const ui = useIdeaUi(slug)
  const device = piece ? 'desktop' : (ui.device ?? 'desktop')
  const review = !!ui.review
  const listed = !ui.listHidden && (blend?.screens.length ?? 0) > 1
  const { data: comments = [] } = useComments(slug, blend?.version ?? 0)
  const openComments = comments.filter((c) => !c.resolvedAt).length
  const [frame, setFrame] = useState<HTMLIFrameElement | null>(null)
  const seen = useRef(latest)

  useEffect(() => {
    if (blends && !blends.length) onClose()
  }, [blends, onClose])

  useEffect(() => {
    const before = seen.current
    seen.current = latest
    if (before === undefined || latest === undefined || latest <= before) return
    const pinned = open.version !== undefined
    toast(`v${latest}`, {
      description: 'versão nova',
      action: pinned ? { label: 'Abrir', onClick: () => onChange({ ...open, version: undefined }) } : undefined,
    })
  }, [latest, open, onChange])

  return (
    <div className="flex h-full flex-col bg-panel">
      <div className="flex h-10 shrink-0 items-center gap-1 border-b border-line pr-2 pl-1.5">
        {!expanded && (
          <Tip label="Blends">
            <Button variant="ghost" size="icon" onClick={onClose} aria-label="Voltar">
              <ArrowLeft />
            </Button>
          </Tip>
        )}
        {blend && blends && (
          <Versions
            blends={blends}
            current={blend}
            className={cn(expanded && 'ml-1.5')}
            onPick={(version) => onChange({ ...open, version: version === latest ? undefined : version })}
          />
        )}
        <nav className="ml-2 flex h-full items-center">
          {TABS.map((t) => (
            <button
              key={t.id}
              onClick={() => onChange({ ...open, tab: t.id })}
              className={cn(
                'relative flex h-full items-center px-2.5 text-[12.5px] transition-colors',
                open.tab === t.id ? 'text-fg' : 'text-faint hover:text-soft',
              )}
            >
              {t.id === 'screens' && piece ? 'Pranchas' : t.label}
              {open.tab === t.id && (
                <motion.span
                  layoutId={`tab-${expanded ? 'x' : 's'}`}
                  className="absolute inset-x-2 -bottom-px h-[2px] rounded-full bg-accent"
                  transition={{ type: 'spring', stiffness: 500, damping: 40 }}
                />
              )}
            </button>
          ))}
        </nav>
        <div className="flex-1" />
        {open.tab === 'screens' && (
          <Tip label={review ? 'Sair da revisão' : 'Revisar: marcar áreas e comentar'}>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => {
                // A lista de comentarios pede espaco: revisar expande o visor.
                if (!review && !expanded) onToggleExpand()
                useNav.getState().patchUi(slug, { review: !review })
              }}
              aria-pressed={review}
              className={cn(review && 'bg-hover text-accent-strong hover:text-accent-strong')}
            >
              <MessageSquarePlus />
              Revisar
              {openComments > 0 && <span className="font-mono text-[11px] text-faint">{openComments}</span>}
            </Button>
          </Tip>
        )}
        {open.tab === 'screens' && (
          <Tip label={fit ? 'Tamanho real' : 'Encaixar'}>
            <Button variant="ghost" size="icon" onClick={toggle} aria-label="Zoom">
              {fit ? <Square /> : <Scan />}
            </Button>
          </Tip>
        )}
        {blend && (
          <Tip label="Abrir pasta">
            <Button variant="ghost" size="icon" onClick={() => backend.reveal(blend.path)} aria-label="Abrir pasta">
              <FolderOpen />
            </Button>
          </Tip>
        )}
        <Tip label={expanded ? 'Recolher' : 'Expandir'} shortcut={expanded ? 'Esc' : undefined}>
          <Button variant="ghost" size="icon" onClick={onToggleExpand} aria-label="Expandir">
            {expanded ? <Minimize2 /> : <Maximize2 />}
          </Button>
        </Tip>
      </div>

      {isPending || !blend ? (
        <div className="flex-1 p-3">
          <Skeleton className="h-full w-full rounded-lg" />
        </div>
      ) : (
        <div key={`${blend.version}-${open.tab}`} className="flex min-h-0 flex-1 flex-col">
          {open.tab === 'screens' && (
            <>
              <div className="flex shrink-0 items-center gap-1 px-3 pt-3">
                {blend.screens.length > 1 && (
                  <Tip label={listed ? 'Esconder lista' : 'Mostrar lista'}>
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => useNav.getState().patchUi(slug, { listHidden: listed })}
                      aria-pressed={listed}
                      aria-label="Lista de telas"
                      className={cn(listed && 'text-accent-strong')}
                    >
                      <PanelLeft />
                    </Button>
                  </Tip>
                )}
                <div className="min-w-0 flex-1 truncate px-1 text-[13px]" title={screen?.file}>
                  {screen && screen.group !== screen.label && <span className="text-faint">{screen.group} · </span>}
                  <span className={cn('text-soft', screen?.status === 'discarded' && 'text-faint line-through')}>{screen?.label}</span>
                </div>
                {screen && <IssuesButton issues={issues.filter((i) => i.file === screen.file)} />}
                {!piece && (
                  <div className="flex shrink-0 items-center gap-0.5 rounded-md bg-bg p-0.5">
                    {DEVICES.map((d) => (
                      <Tip key={d.id} label={d.label}>
                        <button
                          onClick={() => useNav.getState().patchUi(slug, { device: d.id })}
                          aria-label={d.label}
                          className={cn(
                            'flex h-6 w-7 items-center justify-center rounded-[5px] transition-colors [&_svg]:size-3.5',
                            d.id === device ? 'bg-hover text-accent-strong' : 'text-faint hover:text-soft',
                          )}
                        >
                          {d.icon}
                        </button>
                      </Tip>
                    ))}
                  </div>
                )}
              </div>
              <div className="flex min-h-0 flex-1 gap-3 p-3">
                {listed && (
                  <ScreenList
                    screens={blend.screens}
                    active={screen?.file}
                    onOpen={(file) => onChange({ ...open, screen: file })}
                    onStatus={(file, status) => mark(slug, blend.version, file, status)}
                  />
                )}
                {screen ? (
                  <div className="relative min-w-0 flex-1 overflow-hidden rounded-lg border border-line bg-bg">
                    <FramePreview
                      key={fit ? 'fit' : 'actual'}
                      path={screen.path}
                      title={screen.title}
                      tick={screenTick}
                      mode={fit ? 'fit' : 'actual'}
                      device={device}
                      className="h-full w-full"
                      onFrame={setFrame}
                    />
                    {review && (
                      <ReviewLayer
                        slug={slug}
                        version={blend.version}
                        screen={screen.file}
                        device={device}
                        frame={frame}
                        comments={comments}
                        selected={open.comment ?? null}
                        onSelect={(id) => onChange({ ...open, comment: id ?? undefined })}
                      />
                    )}
                  </div>
                ) : (
                  <div className="flex flex-1 items-center justify-center text-faint">{piece ? 'Sem pranchas nesta versão' : 'Sem telas nesta versão'}</div>
                )}
                {review && (
                  <CommentsPanel
                    slug={slug}
                    version={blend.version}
                    comments={comments}
                    screens={blend.screens}
                    screen={screen?.file ?? ''}
                    selected={open.comment ?? null}
                    onGo={(c) => {
                      if (!piece && c.device !== device) useNav.getState().patchUi(slug, { device: c.device })
                      onChange({ ...open, screen: c.screen, comment: c.id })
                    }}
                  />
                )}
              </div>
            </>
          )}
          {open.tab === 'components' && (
            <ComponentsTab slug={slug} version={blend.version} open={open} tick={tick} onChange={onChange} />
          )}
          {open.tab === 'palette' && <PaletteTab slug={slug} version={blend.version} />}
          {open.tab === 'fonts' && <FontsTab slug={slug} version={blend.version} />}
          {open.tab === 'icons' && <IconsTab slug={slug} version={blend.version} />}
          {open.tab === 'tokens' && <TokensTab slug={slug} version={blend.version} />}
          {open.tab === 'assets' && <AssetsTab slug={slug} version={blend.version} path={blend.path} />}
          {open.tab === 'notes' && <NotesTab slug={slug} version={blend.version} />}
        </div>
      )}
    </div>
  )
}

async function mark(slug: string, version: number, file: string, status: ScreenStatus | null) {
  try {
    await vault.organizeScreens(slug, version, [{ file, status }])
    await queryClient.invalidateQueries({ queryKey: keys.blends(slug) })
  } catch (e) {
    toast('Não deu para marcar a tela', { description: e instanceof Error ? e.message : String(e) })
  }
}

function Versions({
  blends,
  current,
  className,
  onPick,
}: {
  blends: BlendVersion[]
  current: BlendVersion
  className?: string
  onPick: (version: number) => void
}) {
  return (
    <Menu
      trigger={
        <button
          className={cn(
            'flex h-7 max-w-64 min-w-0 items-center gap-1.5 rounded-md bg-bg px-2 text-[12.5px] transition-colors hover:bg-hover [&_svg]:size-3.5 [&_svg]:shrink-0 [&_svg]:text-faint',
            className,
          )}
        >
          <span className="font-mono text-[11.5px] text-accent-strong">v{current.version}</span>
          {current.title && <span className="truncate text-soft">{current.title}</span>}
          <ChevronDown />
        </button>
      }
    >
      <div className="max-h-[60vh] w-96 overflow-y-auto">
        {blends.map((b) => (
          <MenuItem key={b.version} onSelect={() => onPick(b.version)}>
            <span
              className={cn(
                'w-9 shrink-0 font-mono text-[11.5px]',
                b.version === current.version ? 'text-accent-strong' : 'text-faint',
              )}
            >
              v{b.version}
            </span>
            <span className="min-w-0 flex-1 truncate">{b.title ?? ''}</span>
            <span className="shrink-0 pl-3 text-[11.5px] text-faint">{timeAgo(b.createdAt)}</span>
          </MenuItem>
        ))}
      </div>
    </Menu>
  )
}
