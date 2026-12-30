import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { Check, ChevronDown, ChevronRight, Eye, EyeOff, MoreHorizontal, Search, Undo2, X } from 'lucide-react'
import { AnimatePresence, motion } from 'motion/react'
import { create } from 'zustand'
import { normalize, screenGroups, type Screen, type ScreenStatus } from '@mocha/core'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Kbd } from '@/components/ui/kbd'
import { ContextMenu, Menu, MenuItem } from '@/components/ui/menu'
import { cn } from '@/lib/cn'

const useFind = create<{ at: number }>(() => ({ at: 0 }))
export const find = () => useFind.setState({ at: Date.now() })

const CROWDED = 24

export function arrange(screens: Screen[]) {
  const fresh = screens.filter((s) => s.fresh)
  const groups = screenGroups(screens)
  return {
    fresh: fresh.length < screens.length ? fresh : [],
    groups: groups.filter((g) => g.screens.length > 1),
    loose: groups.filter((g) => g.screens.length === 1).flatMap((g) => g.screens),
  }
}

const matches = (screens: Screen[], query: string) => {
  const words = normalize(query).split(/\s+/).filter(Boolean)
  return screens.filter((s) => {
    const text = normalize(`${s.title} ${s.file}`)
    return words.every((w) => text.includes(w))
  })
}

export function ScreenList({
  screens,
  active,
  onOpen,
  onStatus,
}: {
  screens: Screen[]
  active?: string
  onOpen: (file: string) => void
  onStatus: (file: string, status: ScreenStatus | null) => void
}) {
  const at = useFind((s) => s.at)
  const input = useRef<HTMLInputElement>(null)
  const list = useRef<HTMLDivElement>(null)
  const [query, setQuery] = useState('')
  const [hi, setHi] = useState(0)
  const [discarded, setDiscarded] = useState(false)
  const activeGroup = screens.find((s) => s.file === active)?.group
  const [closed, setClosed] = useState(() =>
    screens.length > CROWDED ? new Set(screens.map((s) => s.group).filter((g) => g !== activeGroup)) : new Set<string>(),
  )

  const shown = useMemo(() => (discarded ? screens : screens.filter((s) => s.status !== 'discarded')), [screens, discarded])
  const hidden = screens.length - screens.filter((s) => s.status !== 'discarded').length
  const results = useMemo(() => (query.trim() ? matches(shown, query) : null), [shown, query])
  const { fresh, groups, loose } = useMemo(() => arrange(shown), [shown])

  useEffect(() => {
    if (Date.now() - at > 1000) return
    input.current?.focus()
    input.current?.select()
  }, [at])

  useEffect(() => {
    if (!activeGroup) return
    setClosed((c) => (c.has(activeGroup) ? new Set([...c].filter((g) => g !== activeGroup)) : c))
  }, [activeGroup])

  useEffect(() => {
    const el = list.current?.querySelector('[data-hi="true"]') ?? list.current?.querySelector('[data-active="true"]')
    el?.scrollIntoView({ block: 'nearest' })
  }, [active, hi, results])

  const toggle = (group: string) =>
    setClosed((c) => {
      const next = new Set(c)
      if (!next.delete(group)) next.add(group)
      return next
    })

  const row = (s: Screen, label: string, extra?: { hi?: boolean; indent?: boolean }) => (
    <Row
      key={s.file}
      screen={s}
      label={label}
      active={s.file === active}
      hi={extra?.hi}
      indent={extra?.indent}
      onOpen={() => onOpen(s.file)}
      onStatus={(status) => onStatus(s.file, status)}
    />
  )

  return (
    <div className="flex w-60 shrink-0 flex-col">
      <div className="relative mb-2">
        <Search className="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-faint" />
        <Input
          ref={input}
          value={query}
          onChange={(e) => {
            setQuery(e.target.value)
            setHi(0)
          }}
          onKeyDown={(e) => {
            if (e.key === 'Escape') {
              if (query) setQuery('')
              else e.currentTarget.blur()
            }
            if (!results?.length) return
            if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
              e.preventDefault()
              const step = e.key === 'ArrowDown' ? 1 : -1
              setHi((h) => (h + step + results.length) % results.length)
            }
            if (e.key === 'Enter') {
              const pick = results[Math.min(hi, results.length - 1)]
              if (pick) onOpen(pick.file)
              e.currentTarget.blur()
            }
          }}
          placeholder="Buscar tela"
          className="h-8 bg-bg pl-8"
        />
        {!query && (
          <span className="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2">
            <Kbd>Ctrl K</Kbd>
          </span>
        )}
      </div>

      <div ref={list} className="-mr-1 min-h-0 flex-1 overflow-y-auto pr-1">
        {results ? (
          results.length ? (
            results.map((s, i) => row(s, s.title, { hi: i === hi }))
          ) : (
            <div className="px-2 py-3 text-[12px] text-faint">Nada com “{query.trim()}”</div>
          )
        ) : (
          <>
            {fresh.length > 0 && (
              <div className="mb-2">
                <Heading>Novas nesta versão</Heading>
                {fresh.map((s) => row(s, s.title))}
              </div>
            )}
            {groups.map((g) => {
              const open = !closed.has(g.name)
              return (
                <div key={g.name}>
                  <button
                    onClick={() => toggle(g.name)}
                    className="flex h-7 w-full items-center gap-1 rounded-md px-1 text-[12.5px] text-soft transition-colors hover:text-fg [&_svg]:size-3.5 [&_svg]:shrink-0 [&_svg]:text-faint"
                  >
                    {open ? <ChevronDown /> : <ChevronRight />}
                    <span className="truncate">{g.name}</span>
                    <span className="ml-auto pr-1 font-mono text-[11px] text-faint">{g.screens.length}</span>
                  </button>
                  <AnimatePresence initial={false}>
                    {open && (
                      <motion.div
                        initial={{ height: 0, opacity: 0 }}
                        animate={{ height: 'auto', opacity: 1 }}
                        exit={{ height: 0, opacity: 0 }}
                        transition={{ duration: 0.18, ease: [0.22, 1, 0.36, 1] }}
                        className="overflow-hidden"
                      >
                        {g.screens.map((s) => row(s, s.label, { indent: true }))}
                      </motion.div>
                    )}
                  </AnimatePresence>
                </div>
              )
            })}
            {loose.length > 0 && <div className={cn(groups.length > 0 && 'mt-2')}>{loose.map((s) => row(s, s.title))}</div>}
          </>
        )}
      </div>

      {hidden > 0 && (
        <button
          onClick={() => setDiscarded((d) => !d)}
          className="mt-2 flex h-7 items-center gap-1.5 rounded-md px-2 text-[12px] text-faint transition-colors hover:text-soft [&_svg]:size-3.5"
        >
          {discarded ? <EyeOff /> : <Eye />}
          {hidden === 1 ? '1 descartada' : `${hidden} descartadas`}
        </button>
      )}
    </div>
  )
}

const Heading = ({ children }: { children: ReactNode }) => (
  <div className="px-2 pt-1 pb-1 text-[10.5px] font-medium tracking-[0.08em] text-faint uppercase">{children}</div>
)

function Row({
  screen,
  label,
  active,
  hi,
  indent,
  onOpen,
  onStatus,
}: {
  screen: Screen
  label: string
  active: boolean
  hi?: boolean
  indent?: boolean
  onOpen: () => void
  onStatus: (status: ScreenStatus | null) => void
}) {
  const chosen = screen.status === 'chosen'
  const dropped = screen.status === 'discarded'
  const items = (
    <>
      <MenuItem icon={<Check />} onSelect={() => onStatus(chosen ? null : 'chosen')}>
        {chosen ? 'Desmarcar escolhida' : 'Escolhida'}
      </MenuItem>
      <MenuItem icon={dropped ? <Undo2 /> : <X />} onSelect={() => onStatus(dropped ? null : 'discarded')}>
        {dropped ? 'Restaurar' : 'Descartar'}
      </MenuItem>
    </>
  )
  return (
    <ContextMenu menu={items}>
      <div
        data-active={active}
        data-hi={hi}
        className={cn(
          'group/row flex h-7 items-center gap-1.5 rounded-md pr-0.5 transition-colors',
          indent ? 'pl-5' : 'pl-2',
          active ? 'bg-hover text-fg' : hi ? 'bg-raised text-soft' : 'text-muted hover:bg-raised hover:text-soft',
        )}
      >
        <button
          onClick={onOpen}
          title={screen.file}
          className={cn('min-w-0 flex-1 truncate text-left text-[12.5px]', dropped && 'text-faint line-through')}
        >
          {label}
        </button>
        {screen.fresh && <span className="size-1.5 shrink-0 rounded-full bg-accent" />}
        {chosen && <Check className="size-3.5 shrink-0 text-accent-strong" />}
        <Menu
          align="end"
          trigger={
            <Button
              variant="ghost"
              size="icon-sm"
              className="shrink-0 opacity-0 group-hover/row:opacity-100 aria-expanded:opacity-100"
              aria-label="Mais"
            >
              <MoreHorizontal />
            </Button>
          }
        >
          {items}
        </Menu>
      </div>
    </ContextMenu>
  )
}
