import { useEffect, useRef, useState } from 'react'
import { Folder, Images, Pencil, Plus, Trash2 } from 'lucide-react'
import { Reorder } from 'motion/react'
import { toast } from 'sonner'
import type { ReferenceFolder, Topic } from '@mocha/core'
import { Confirm } from '@/components/confirm'
import { Button } from '@/components/ui/button'
import { ContextMenu, MenuItem, MenuSeparator } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Tip } from '@/components/ui/tooltip'
import { cn } from '@/lib/cn'
import { keys, queryClient, useReferenceFolders, useReferences, useTopics, vault } from '@/lib/vault'
import { useReferenceDrop } from './references'

const item = 'group relative flex h-8 w-full items-center rounded-md px-2.5 text-left text-[13px] transition-colors'
const itemState = (active: boolean) => (active ? 'bg-hover text-fg' : 'text-muted hover:bg-raised hover:text-soft')
const Marker = () => <span className="absolute top-2 bottom-2 left-0 w-[2px] rounded-full bg-accent" />

/** Abre a raiz do quadro; soltar uma imagem aqui tira ela da pasta. */
function ReferencesItem({ slug, active, count, onClick }: { slug: string; active: boolean; count?: number; onClick: () => void }) {
  const [over, drop] = useReferenceDrop(slug, '')
  return (
    <button onClick={onClick} {...drop} className={cn(item, itemState(active), over && 'bg-accent-wash text-accent-strong')}>
      {active && <Marker />}
      <Images className={cn('mr-2 size-3.5 shrink-0', active ? 'text-accent-strong' : 'text-faint')} />
      <span className="truncate">Referências</span>
      {!!count && <span className="ml-auto pl-2 font-mono text-[11px] text-faint">{count}</span>}
    </button>
  )
}

/** Uma pasta do quadro, abaixo de Referencias; aceita imagens arrastadas do quadro. */
function FolderItem({
  slug,
  folder,
  active,
  onClick,
}: {
  slug: string
  folder: ReferenceFolder
  active: boolean
  onClick: () => void
}) {
  const [over, drop] = useReferenceDrop(slug, folder.name)
  return (
    <button
      onClick={onClick}
      {...drop}
      className={cn(item, 'pl-7', itemState(active), over && 'bg-accent-wash text-accent-strong')}
    >
      {active && <Marker />}
      <Folder className={cn('mr-2 size-3.5 shrink-0', active || over ? 'text-accent-strong' : 'text-faint')} />
      <span className="truncate">{folder.name}</span>
      {!!folder.count && <span className="ml-auto pl-2 font-mono text-[11px] text-faint">{folder.count}</span>}
    </button>
  )
}

export function TopicsSidebar({
  slug,
  selected,
  references,
  onSelect,
  onCreated,
  onReferences,
}: {
  slug: string
  selected?: string
  /** Pasta do quadro de referencias aberta no lugar de um topico (`''`: a raiz); sem quadro, `undefined`. */
  references: string | undefined
  onSelect: (title: string) => void
  onCreated: (title: string) => void
  onReferences: (folder: string) => void
}) {
  const { data: topics, isPending } = useTopics(slug)
  const { data: refs } = useReferences(slug)
  const { data: folders } = useReferenceFolders(slug)
  const [order, setOrder] = useState<string[]>([])
  const [renaming, setRenaming] = useState<string | null>(null)
  const [trashing, setTrashing] = useState<Topic | null>(null)
  const dragging = useRef(false)
  const orderRef = useRef(order)
  orderRef.current = order

  useEffect(() => {
    if (topics && !dragging.current) setOrder(topics.map((t) => t.title))
  }, [topics])

  const refresh = () => queryClient.invalidateQueries({ queryKey: keys.idea(slug) })

  const create = async () => {
    const topic = await vault.createTopic(slug)
    await refresh()
    onCreated(topic.title)
  }

  const rename = async (from: string, to: string) => {
    setRenaming(null)
    if (!to.trim() || to === from) return
    const final = await vault.renameTopic(slug, from, to)
    await refresh()
    if (selected === from) onSelect(final)
  }

  return (
    <div className="flex h-full flex-col">
      <div className="flex h-10 shrink-0 items-center justify-between pr-2 pl-4">
        <span className="text-[11px] font-medium tracking-[0.08em] text-faint uppercase">Briefing</span>
        <Tip label="Novo tópico">
          <Button variant="ghost" size="icon-sm" onClick={create} aria-label="Novo tópico">
            <Plus />
          </Button>
        </Tip>
      </div>
      <div className="flex-1 overflow-y-auto px-2 pb-4">
        <ReferencesItem slug={slug} active={references === ''} count={refs?.length} onClick={() => onReferences('')} />
        {folders?.map((f) => (
          <FolderItem key={f.name} slug={slug} folder={f} active={references === f.name} onClick={() => onReferences(f.name)} />
        ))}
        <div className="mx-2.5 my-2 h-px bg-line" />
        {isPending ? (
          <div className="space-y-2 px-2 pt-1">
            {[70, 55, 80].map((w) => (
              <Skeleton key={w} className="h-5" style={{ width: `${w}%` }} />
            ))}
          </div>
        ) : (
          <Reorder.Group
            axis="y"
            values={order}
            onReorder={setOrder}
            className="space-y-px"
          >
            {order.map((title) => (
              <Reorder.Item
                key={title}
                value={title}
                onDragStart={() => (dragging.current = true)}
                onDragEnd={async () => {
                  dragging.current = false
                  await vault.reorderTopics(slug, orderRef.current)
                  await refresh()
                }}
                className="relative"
                whileDrag={{ scale: 1.02, zIndex: 10 }}
              >
                {renaming === title ? (
                  <RenameInput initial={title} onDone={(v) => rename(title, v)} />
                ) : (
                  <ContextMenu
                    menu={
                      <>
                        <MenuItem icon={<Pencil />} onSelect={() => setRenaming(title)}>
                          Renomear
                        </MenuItem>
                        <MenuSeparator />
                        <MenuItem
                          icon={<Trash2 />}
                          danger
                          onSelect={() => setTrashing(topics?.find((t) => t.title === title) ?? null)}
                        >
                          Mover para a lixeira
                        </MenuItem>
                      </>
                    }
                  >
                    <button
                      onClick={() => onSelect(title)}
                      onDoubleClick={() => setRenaming(title)}
                      className={cn(item, itemState(selected === title))}
                    >
                      {selected === title && <Marker />}
                      <span className="truncate">{title}</span>
                    </button>
                  </ContextMenu>
                )}
              </Reorder.Item>
            ))}
          </Reorder.Group>
        )}
      </div>
      <Confirm
        open={!!trashing}
        onOpenChange={(o) => !o && setTrashing(null)}
        title={`Mover “${trashing?.title}” para a lixeira?`}
        action="Mover"
        onConfirm={async () => {
          if (!trashing) return
          await vault.trashTopic(slug, trashing.title)
          await refresh()
          if (selected === trashing.title) {
            const next = order.find((t) => t !== trashing.title)
            if (next) onSelect(next)
          }
          toast('Tópico na lixeira do vault')
        }}
      />
    </div>
  )
}

function RenameInput({ initial, onDone }: { initial: string; onDone: (value: string) => void }) {
  const [value, setValue] = useState(initial)
  const done = useRef(false)
  const finish = (v: string) => {
    if (done.current) return
    done.current = true
    onDone(v)
  }
  return (
    <input
      autoFocus
      value={value}
      onChange={(e) => setValue(e.target.value)}
      onFocus={(e) => e.currentTarget.select()}
      onBlur={() => finish(value)}
      onKeyDown={(e) => {
        if (e.key === 'Enter') finish(value)
        if (e.key === 'Escape') finish(initial)
      }}
      className="h-8 w-full rounded-md border border-accent/60 bg-bg px-2.5 text-[13px] text-fg outline-none"
    />
  )
}
