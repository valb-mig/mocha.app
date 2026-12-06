import { useEffect, useLayoutEffect, useRef, useState, type RefObject } from 'react'
import {
  ArrowUpRight,
  ChevronLeft,
  ChevronRight,
  CornerLeftUp,
  Folder,
  FolderInput,
  FolderOpen,
  FolderPlus,
  ImagePlus,
  Link2,
  MoreHorizontal,
  Pencil,
  Plus,
  Trash2,
} from 'lucide-react'
import { AnimatePresence, motion } from 'motion/react'
import { toast } from 'sonner'
import { splitReference, type Reference, type ReferenceFolder } from '@mocha/core'
import { Confirm } from '@/components/confirm'
import { useImageDrop } from '@/components/dropzone'
import { Button } from '@/components/ui/button'
import { Dialog } from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { ContextMenu, Menu, MenuItem, MenuSeparator, MenuSub } from '@/components/ui/menu'
import { Skeleton } from '@/components/ui/skeleton'
import { Tip } from '@/components/ui/tooltip'
import { backend } from '@/lib/backend'
import { cn } from '@/lib/cn'
import { images, upload } from '@/lib/files'
import { fileSize, timeAgo } from '@/lib/time'
import { keys, queryClient, useReferenceFolders, useReferences, vault } from '@/lib/vault'

const COLUMN = 180
const GAP = 12

/** A data entra na URL: imagem trocada no disco com o mesmo nome recarrega. */
const src = (r: Reference) => `${backend.fileUrl(r.path)}?v=${Math.round(r.mtime)}`

/**
 * No quadro vai a miniatura (640px, gerada pelo protocolo): o WebKitGTK guarda
 * cada imagem visivel decodificada no tamanho original, ~48 MB numa foto de
 * 12 MP. A original so no visor.
 */
const thumbSrc = (r: Reference) => `${backend.fileUrl(r.path)}?thumb&v=${Math.round(r.mtime)}`

/** Miniaturas ja carregadas: o cartao remontado numa coluna nova nasce com a altura certa. */
const loadedThumbs = new Set<string>()

const isTyping = (el: EventTarget | null) => el instanceof HTMLElement && !!el.closest('input, textarea')

const refresh = (slug: string) => queryClient.invalidateQueries({ queryKey: keys.idea(slug) })

/** `br.pinterest.com` de `https://br.pinterest.com/pin/...`. */
function site(link: string): string {
  try {
    return new URL(link).hostname.replace(/^www\./, '')
  } catch {
    return link
  }
}

/** Baixa pelo lado nativo (a webview esbarra no CORS) e avisa o andamento. */
async function addFromUrl(slug: string, url: string, link: string | undefined, folder: string) {
  const id = toast.loading('Buscando a imagem…', { description: site(url) })
  try {
    const ref = await vault.addReferenceFromUrl(slug, url, backend.http, { link, folder })
    await refresh(slug)
    toast(ref.existed ? 'Já estava no quadro' : 'Referência adicionada', {
      id,
      description: ref.link ? site(ref.link) : undefined,
    })
  } catch (e) {
    toast.error('Não deu para adicionar', {
      id,
      description: e instanceof Error ? e.message : String(e),
      duration: 6000,
    })
  }
}

async function trash(slug: string, r: Reference) {
  await vault.trashReference(slug, r.id)
  await refresh(slug)
  toast('Imagem na lixeira do vault')
}

async function move(slug: string, id: string, folder: string) {
  if (splitReference(id).folder === folder) return
  try {
    await vault.moveReference(slug, id, folder)
    await refresh(slug)
    toast(folder ? `Movida para ${folder}` : 'Movida para fora de pasta')
  } catch (e) {
    toast.error('Não deu para mover', { description: e instanceof Error ? e.message : String(e) })
  }
}

/** Arrastada de um cartao do quadro; arquivos e links vindos de fora tem outros tipos. */
const REF_MIME = 'application/x-mocha-referencia'

/** Alvo onde soltar uma imagem do quadro para leva-la a `folder` (`''`: fora de pasta). */
export function useReferenceDrop(slug: string, folder: string) {
  const [over, setOver] = useState(false)
  const props = {
    onDragOver: (e: React.DragEvent) => {
      if (!e.dataTransfer.types.includes(REF_MIME)) return
      e.preventDefault()
      e.dataTransfer.dropEffect = 'move'
      setOver(true)
    },
    onDragLeave: (e: React.DragEvent) => {
      if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setOver(false)
    },
    onDrop: (e: React.DragEvent) => {
      setOver(false)
      const id = e.dataTransfer.getData(REF_MIME)
      if (!id) return
      e.preventDefault()
      void move(slug, id, folder)
    },
  }
  return [over, props] as const
}

type Naming = { mode: 'create' } | { mode: 'rename'; from: string } | { mode: 'move'; ref: Reference }

/**
 * Quadro de imagens da ideia, em `referencias/`, separado em pastas (uma por
 * contexto). Solte, cole ou escolha: entra na pasta aberta.
 */
export function ReferencesPane({ slug, folder, onFolder }: { slug: string; folder: string; onFolder: (folder: string) => void }) {
  const { data: folders } = useReferenceFolders(slug)
  const { data: refs, isPending } = useReferences(slug, folder)
  const [viewing, setViewing] = useState<string | null>(null)
  const [trashing, setTrashing] = useState<Reference | null>(null)
  const [trashingFolder, setTrashingFolder] = useState<ReferenceFolder | null>(null)
  const [naming, setNaming] = useState<Naming | null>(null)
  const [linking, setLinking] = useState(false)
  const input = useRef<HTMLInputElement>(null)
  // Pasta que acabou de ser criada ou renomeada aqui: a lista ainda nao tem ela.
  const arriving = useRef<string | null>(null)

  // Pasta apagada ou renomeada por fora: volta para a raiz.
  useEffect(() => {
    if (folder && folders && folder !== arriving.current && !folders.some((f) => f.name === folder)) onFolder('')
  }, [folder, folders, onFolder])

  const enter = (name: string) => {
    arriving.current = name
    onFolder(name)
  }

  const add = async (files: File[]) => {
    await vault.addReferences(slug, await Promise.all(files.map(upload)), folder)
    await refresh(slug)
  }
  const dragging = useImageDrop(
    (files) => void add(files),
    (url, link) => void addFromUrl(slug, url, link, folder),
  )
  const pick = () => input.current?.click()

  const name = async (value: string) => {
    if (!naming) return
    try {
      if (naming.mode === 'create') {
        enter(await vault.createReferenceFolder(slug, value))
      } else if (naming.mode === 'rename') {
        const renamed = await vault.renameReferenceFolder(slug, naming.from, value)
        if (folder === naming.from) enter(renamed)
      } else {
        const created = await vault.createReferenceFolder(slug, value)
        await vault.moveReference(slug, naming.ref.id, created)
        toast(`Movida para ${created}`)
      }
      await refresh(slug)
    } catch (e) {
      toast.error('Não deu', { description: e instanceof Error ? e.message : String(e) })
    } finally {
      arriving.current = null
    }
  }

  const trashFolder = async (f: ReferenceFolder) => {
    await vault.trashReferenceFolder(slug, f.name)
    if (folder === f.name) onFolder('')
    await refresh(slug)
    toast(`Pasta “${f.name}” na lixeira do vault`)
  }

  const current = folders?.find((f) => f.name === folder)
  const loose = refs ?? []
  const showFolders = !folder && !!folders?.length
  const total = folder ? loose.length : (folders?.reduce((n, f) => n + f.count, 0) ?? 0) + loose.length
  const empty = !loose.length && !showFolders
  const actions = {
    onOpen: (r: Reference) => setViewing(r.id),
    onTrash: setTrashing,
    onMove: (r: Reference, to: string) => void move(slug, r.id, to),
    onMoveNew: (r: Reference) => setNaming({ mode: 'move', ref: r }),
  }

  return (
    <div className="relative flex h-full flex-col">
      <input
        ref={input}
        type="file"
        accept="image/*"
        multiple
        hidden
        onChange={(e) => {
          const picked = images(e.target.files)
          e.target.value = ''
          if (picked.length) void add(picked)
        }}
      />
      <div className="flex shrink-0 items-end gap-3 px-8 pt-10 pb-6">
        <div className="min-w-0">
          {folder && <RootCrumb slug={slug} onClick={() => onFolder('')} />}
          <h1 className="truncate font-serif text-[34px] leading-tight font-semibold tracking-[-0.02em] text-fg">
            {folder || 'Referências'}
          </h1>
        </div>
        {!!total && <span className="mb-2 font-mono text-[12px] text-faint">{total}</span>}
        <div className="flex-1" />
        {!folder && !empty && (
          <Tip label="Nova pasta">
            <Button variant="ghost" size="icon" className="mb-1.5" onClick={() => setNaming({ mode: 'create' })} aria-label="Nova pasta">
              <FolderPlus />
            </Button>
          </Tip>
        )}
        {!empty && (
          <Menu
            align="end"
            trigger={
              <Button size="sm" className="mb-1.5">
                <Plus /> Adicionar
              </Button>
            }
          >
            <MenuItem icon={<ImagePlus />} onSelect={pick}>
              Imagens do computador…
            </MenuItem>
            <MenuItem icon={<Link2 />} onSelect={() => setLinking(true)}>
              De um link…
            </MenuItem>
          </Menu>
        )}
        {current && (
          <Menu
            align="end"
            trigger={
              <Button variant="ghost" size="icon" className="mb-1.5" aria-label="Pasta">
                <MoreHorizontal />
              </Button>
            }
          >
            <MenuItem icon={<Pencil />} onSelect={() => setNaming({ mode: 'rename', from: current.name })}>
              Renomear
            </MenuItem>
            <MenuItem icon={<FolderOpen />} onSelect={() => backend.reveal(current.path)}>
              Mostrar na pasta
            </MenuItem>
            <MenuSeparator />
            <MenuItem icon={<Trash2 />} danger onSelect={() => setTrashingFolder(current)}>
              Mover para a lixeira
            </MenuItem>
          </Menu>
        )}
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto px-8 pb-10">
        {isPending ? (
          <div className="flex gap-3">
            {[[160, 220], [240, 120], [130, 200]].map((heights, i) => (
              <div key={i} className="flex flex-1 flex-col gap-3">
                {heights.map((h) => (
                  <Skeleton key={h} className="rounded-lg" style={{ height: h }} />
                ))}
              </div>
            ))}
          </div>
        ) : empty ? (
          <EmptyBoard
            inFolder={!!folder}
            onPick={pick}
            onLink={() => setLinking(true)}
            onFolder={folder ? undefined : () => setNaming({ mode: 'create' })}
          />
        ) : (
          <>
            {showFolders && (
              <div className="grid gap-3" style={{ gridTemplateColumns: `repeat(auto-fill, minmax(${COLUMN}px, 1fr))` }}>
                {folders.map((f) => (
                  <FolderCard
                    key={f.name}
                    slug={slug}
                    folder={f}
                    onOpen={() => onFolder(f.name)}
                    onRename={() => setNaming({ mode: 'rename', from: f.name })}
                    onTrash={() => setTrashingFolder(f)}
                  />
                ))}
              </div>
            )}
            {showFolders && !!loose.length && (
              <h2 className="mt-9 mb-3 text-[11px] font-medium tracking-[0.08em] text-faint uppercase">Fora de pasta</h2>
            )}
            {!!loose.length && <Masonry refs={loose} folders={folders ?? []} {...actions} />}
          </>
        )}
      </div>

      <AnimatePresence>
        {dragging && (
          <motion.div
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
            transition={{ duration: 0.12 }}
            className="pointer-events-none absolute inset-0 z-10 bg-bg/85 p-3"
          >
            <div className="flex size-full items-center justify-center gap-2 rounded-xl border-2 border-dashed border-accent/70 text-accent-strong">
              <ImagePlus className="size-4" /> {folder ? `Solte para adicionar em ${folder}` : 'Solte para adicionar'}
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      <Lightbox
        slug={slug}
        refs={loose}
        folders={folders ?? []}
        id={viewing}
        onId={setViewing}
        onMoveNew={(r) => {
          setViewing(null)
          setNaming({ mode: 'move', ref: r })
        }}
      />
      <LinkDialog open={linking} onOpenChange={setLinking} onSubmit={(url) => void addFromUrl(slug, url, undefined, folder)} />
      <FolderNameDialog naming={naming} onClose={() => setNaming(null)} onSubmit={(value) => void name(value)} />
      <Confirm
        open={!!trashing}
        onOpenChange={(o) => !o && setTrashing(null)}
        title={`Mover “${trashing?.file}” para a lixeira?`}
        action="Mover"
        onConfirm={() => trashing && void trash(slug, trashing)}
      />
      <Confirm
        open={!!trashingFolder}
        onOpenChange={(o) => !o && setTrashingFolder(null)}
        title={`Mover a pasta “${trashingFolder?.name}” para a lixeira?`}
        action="Mover"
        onConfirm={() => trashingFolder && void trashFolder(trashingFolder)}
      >
        {trashingFolder?.count
          ? `${trashingFolder.count === 1 ? 'A imagem vai junto' : `As ${trashingFolder.count} imagens vão junto`}, com as notas. Dá para recuperar em .lixeira no vault.`
          : 'A pasta está vazia.'}
      </Confirm>
    </div>
  )
}

/** Volta para a raiz; soltar uma imagem aqui tira ela da pasta. */
function RootCrumb({ slug, onClick }: { slug: string; onClick: () => void }) {
  const [over, drop] = useReferenceDrop(slug, '')
  return (
    <button
      onClick={onClick}
      {...drop}
      className={cn(
        '-ml-1.5 mb-0.5 flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[12.5px] transition-colors',
        over ? 'bg-accent-wash text-accent-strong' : 'text-faint hover:text-soft',
      )}
    >
      <ChevronLeft className="size-3.5" /> Referências
    </button>
  )
}

/** Capa no jeito do Pinterest: a mais nova grande, as duas seguintes ao lado. */
function FolderCard({
  slug,
  folder: f,
  onOpen,
  onRename,
  onTrash,
}: {
  slug: string
  folder: ReferenceFolder
  onOpen: () => void
  onRename: () => void
  onTrash: () => void
}) {
  const [over, drop] = useReferenceDrop(slug, f.name)
  const [a, b, c] = f.covers
  return (
    <ContextMenu
      menu={
        <>
          <MenuItem icon={<Pencil />} onSelect={onRename}>
            Renomear
          </MenuItem>
          <MenuItem icon={<FolderOpen />} onSelect={() => backend.reveal(f.path)}>
            Mostrar na pasta
          </MenuItem>
          <MenuSeparator />
          <MenuItem icon={<Trash2 />} danger onSelect={onTrash}>
            Mover para a lixeira
          </MenuItem>
        </>
      }
    >
      <button onClick={onOpen} {...drop} className="group block w-full text-left">
        <div
          className={cn(
            'grid aspect-[4/3] grid-cols-[2fr_1fr] grid-rows-2 gap-px overflow-hidden rounded-lg border bg-line transition-[border-color,transform,box-shadow] duration-200 group-hover:-translate-y-0.5',
            over ? 'border-accent ring-2 ring-accent/40' : 'border-line group-hover:border-line-strong',
          )}
        >
          {a ? (
            <Cover r={a} className={cn('row-span-2', !b && 'col-span-2')} />
          ) : (
            <div className="col-span-2 row-span-2 flex items-center justify-center bg-raised text-faint">
              <Folder className="size-6" strokeWidth={1.5} />
            </div>
          )}
          {b && <Cover r={b} className={cn(!c && 'row-span-2')} />}
          {c && <Cover r={c} />}
        </div>
        <div className="mt-2 flex items-center gap-1.5 px-0.5">
          <Folder className={cn('size-3.5 shrink-0', over ? 'text-accent-strong' : 'text-faint')} />
          <span className="truncate text-[13px] text-soft transition-colors group-hover:text-fg">{f.name}</span>
          <span className="ml-auto pl-2 font-mono text-[11px] text-faint">{f.count}</span>
        </div>
      </button>
    </ContextMenu>
  )
}

const Cover = ({ r, className }: { r: Reference; className?: string }) => (
  <img
    src={thumbSrc(r)}
    alt=""
    loading="lazy"
    decoding="async"
    draggable={false}
    className={cn('size-full min-h-0 bg-raised object-cover', className)}
  />
)

/** Destinos de "Mover para": fora de pasta, as outras pastas e uma nova. */
function MoveItems({
  current,
  folders,
  onMove,
  onNew,
}: {
  current: string
  folders: ReferenceFolder[]
  onMove: (folder: string) => void
  onNew: () => void
}) {
  const others = folders.filter((f) => f.name !== current)
  return (
    <>
      {current && (
        <MenuItem icon={<CornerLeftUp />} onSelect={() => onMove('')}>
          Fora de pasta
        </MenuItem>
      )}
      {others.map((f) => (
        <MenuItem key={f.name} icon={<Folder />} onSelect={() => onMove(f.name)}>
          <span className="max-w-56 truncate">{f.name}</span>
        </MenuItem>
      ))}
      {(current || !!others.length) && <MenuSeparator />}
      <MenuItem icon={<FolderPlus />} onSelect={onNew}>
        Nova pasta…
      </MenuItem>
    </>
  )
}

function FolderNameDialog({
  naming,
  onClose,
  onSubmit,
}: {
  naming: Naming | null
  onClose: () => void
  onSubmit: (name: string) => void
}) {
  const initial = naming?.mode === 'rename' ? naming.from : ''
  const [value, setValue] = useState(initial)
  useEffect(() => {
    if (naming) setValue(initial)
  }, [naming, initial])
  const title = naming?.mode === 'rename' ? 'Renomear pasta' : naming?.mode === 'move' ? 'Mover para uma pasta nova' : 'Nova pasta'
  const action = naming?.mode === 'rename' ? 'Renomear' : naming?.mode === 'move' ? 'Criar e mover' : 'Criar'

  return (
    <Dialog open={!!naming} onOpenChange={(o) => !o && onClose()} title={title}>
      <form
        onSubmit={(e) => {
          e.preventDefault()
          if (!value.trim()) return
          onSubmit(value.trim())
          onClose()
        }}
      >
        <Input
          autoFocus
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onFocus={(e) => e.currentTarget.select()}
          placeholder="Checkout, Tipografia, Concorrentes…"
        />
        <p className="mt-2 text-[12px] leading-relaxed text-faint">
          Cada pasta é um contexto: dá para pedir ao agente que olhe só as imagens dela. No disco, é uma pasta dentro de
          referencias/.
        </p>
        <div className="mt-5 flex justify-end gap-2">
          <Button variant="ghost" onClick={onClose}>
            Cancelar
          </Button>
          <Button type="submit" variant="primary" disabled={!value.trim()}>
            {action}
          </Button>
        </div>
      </form>
    </Dialog>
  )
}

/** Colunas de largura minima `COLUMN`, quantas couberem. */
function useColumns(ref: RefObject<HTMLElement | null>) {
  const [count, setCount] = useState(0)
  useLayoutEffect(() => {
    const el = ref.current
    if (!el) return
    const fit = () => setCount(Math.max(1, Math.floor((el.clientWidth + GAP) / (COLUMN + GAP))))
    fit()
    const observer = new ResizeObserver(fit)
    observer.observe(el)
    return () => observer.disconnect()
  }, [ref])
  return count
}

/**
 * Distribui em colunas da esquerda para a direita, como o Pinterest: a mais
 * nova fica no topo a esquerda. CSS `columns` encheria uma coluna de cada vez.
 */
function Masonry({
  refs,
  folders,
  onOpen,
  onTrash,
  onMove,
  onMoveNew,
}: {
  refs: Reference[]
  folders: ReferenceFolder[]
  onOpen: (r: Reference) => void
  onTrash: (r: Reference) => void
  onMove: (r: Reference, folder: string) => void
  onMoveNew: (r: Reference) => void
}) {
  const host = useRef<HTMLDivElement>(null)
  const count = useColumns(host)
  // Uma imagem nova redistribui as colunas e remonta os cartoes; so ela anima.
  const known = useRef(new Set<string>())
  useEffect(() => {
    for (const r of refs) known.current.add(r.id)
  }, [refs])

  return (
    <div ref={host} className="flex items-start" style={{ gap: GAP }}>
      {Array.from({ length: count }, (_, c) => (
        <div key={c} className="flex min-w-0 flex-1 flex-col" style={{ gap: GAP }}>
          {refs.map((r, i) =>
            i % count === c ? (
              <Card
                key={r.id}
                reference={r}
                folders={folders}
                delay={known.current.has(r.id) ? null : Math.min(i, 16) * 0.03}
                onOpen={() => onOpen(r)}
                onTrash={() => onTrash(r)}
                onMove={(to) => onMove(r, to)}
                onMoveNew={() => onMoveNew(r)}
              />
            ) : null,
          )}
        </div>
      ))}
    </div>
  )
}

function Card({
  reference: r,
  folders,
  delay,
  onOpen,
  onTrash,
  onMove,
  onMoveNew,
}: {
  reference: Reference
  folders: ReferenceFolder[]
  /** `null`: ja estava no quadro, entra sem animar. */
  delay: number | null
  onOpen: () => void
  onTrash: () => void
  onMove: (folder: string) => void
  onMoveNew: () => void
}) {
  const thumb = thumbSrc(r)
  const [loaded, setLoaded] = useState(() => loadedThumbs.has(thumb))
  return (
    <motion.div
      initial={delay === null ? false : { opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0, transition: { delay: delay ?? 0, duration: 0.3, ease: [0.22, 1, 0.36, 1] } }}
    >
      <ContextMenu
        menu={
          <>
            {r.link && (
              <MenuItem icon={<ArrowUpRight />} onSelect={() => backend.openUrl(r.link!)}>
                Abrir link
              </MenuItem>
            )}
            <MenuSub icon={<FolderInput />} label="Mover para">
              <MoveItems current={r.folder} folders={folders} onMove={onMove} onNew={onMoveNew} />
            </MenuSub>
            <MenuItem icon={<FolderOpen />} onSelect={() => backend.reveal(r.path)}>
              Mostrar na pasta
            </MenuItem>
            <MenuSeparator />
            <MenuItem icon={<Trash2 />} danger onSelect={onTrash}>
              Mover para a lixeira
            </MenuItem>
          </>
        }
      >
        <button
          onClick={onOpen}
          draggable
          onDragStart={(e) => {
            // So o tipo do quadro: sem link nem arquivo, o soltar de fora nao reage.
            e.dataTransfer.clearData()
            e.dataTransfer.setData(REF_MIME, r.id)
            e.dataTransfer.effectAllowed = 'move'
          }}
          className="group block w-full text-left"
        >
          {/* Altura provisoria ate carregar: sem ela, toda imagem tem altura 0 e o `lazy` pede todas. */}
          <div
            className={cn(
              'overflow-hidden rounded-lg border border-line bg-raised transition-[border-color,transform] duration-200 group-hover:-translate-y-0.5 group-hover:border-line-strong',
              !loaded && 'aspect-[4/5]',
            )}
          >
            <img
              src={thumb}
              alt={r.note || r.file}
              loading="lazy"
              decoding="async"
              draggable={false}
              onLoad={() => {
                loadedThumbs.add(thumb)
                setLoaded(true)
              }}
              className="block h-auto w-full"
            />
          </div>
          {r.note && (
            <p className="mt-1.5 line-clamp-2 px-0.5 text-[12px] leading-snug text-muted transition-colors group-hover:text-soft">
              {r.note}
            </p>
          )}
          {r.link && (
            <p className={cn('flex items-center gap-1 truncate px-0.5 text-[11.5px] text-faint', r.note ? 'mt-0.5' : 'mt-1.5')}>
              <Link2 className="size-3 shrink-0" />
              <span className="truncate">{site(r.link)}</span>
            </p>
          )}
        </button>
      </ContextMenu>
    </motion.div>
  )
}

function EmptyBoard({
  inFolder,
  onPick,
  onLink,
  onFolder,
}: {
  inFolder: boolean
  onPick: () => void
  onLink: () => void
  /** Na raiz: criar a primeira pasta. */
  onFolder?: () => void
}) {
  return (
    <motion.div
      initial={{ opacity: 0, y: 6 }}
      animate={{ opacity: 1, y: 0 }}
      className="flex flex-col items-center gap-6 pt-[12vh] pb-10"
    >
      <div className="flex items-start gap-2">
        {[
          [44, 30],
          [26, 52],
          [38, 34],
        ].map(([top, bottom], i) => (
          <div key={i} className="flex w-12 flex-col gap-2">
            <div
              className={cn('rounded-md border', i === 1 ? 'border-accent/40 bg-accent-wash' : 'border-line-strong bg-raised')}
              style={{ height: top }}
            />
            <div className="rounded-md border border-line bg-raised/60" style={{ height: bottom }} />
          </div>
        ))}
      </div>
      <div className="text-center text-muted">
        {inFolder ? 'Pasta vazia. Solte ou cole imagens e links aqui' : 'Solte ou cole imagens e links'}
      </div>
      <div className="flex gap-2">
        <Button onClick={onPick}>
          <ImagePlus /> Escolher imagens
        </Button>
        <Button variant="ghost" onClick={onLink}>
          <Link2 /> De um link
        </Button>
        {onFolder && (
          <Button variant="ghost" onClick={onFolder}>
            <FolderPlus /> Nova pasta
          </Button>
        )}
      </div>
    </motion.div>
  )
}

function Lightbox({
  slug,
  refs,
  folders,
  id,
  onId,
  onMoveNew,
}: {
  slug: string
  refs: Reference[]
  folders: ReferenceFolder[]
  id: string | null
  onId: (id: string | null) => void
  onMoveNew: (r: Reference) => void
}) {
  const [trashing, setTrashing] = useState(false)
  const index = refs.findIndex((r) => r.id === id)
  const current = refs[index]
  // Segura a ultima imagem enquanto o dialogo fecha, para nao esvaziar na saida.
  const last = useRef(current)
  if (current) last.current = current
  const shown = current ?? last.current

  // Na captura: o popup do base-ui nao deixa as setas subirem ate a janela.
  useEffect(() => {
    if (index < 0 || refs.length < 2 || trashing) return
    const onKey = (e: KeyboardEvent) => {
      if (isTyping(e.target)) return
      const step = e.key === 'ArrowLeft' ? -1 : e.key === 'ArrowRight' ? 1 : 0
      if (step) onId(refs[(index + step + refs.length) % refs.length]!.id)
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  }, [index, refs, onId, trashing])

  const go = (step: number) => onId(refs[(index + step + refs.length) % refs.length]!.id)
  // Saiu desta pasta (lixeira ou outra pasta): mostra a vizinha.
  const leave = () => onId((refs[index + 1] ?? refs[index - 1])?.id ?? null)

  return (
    <Dialog
      open={!!current}
      onOpenChange={(o) => !o && onId(null)}
      className="flex h-full max-w-6xl overflow-hidden p-0"
    >
      {shown && (
        <>
          <div className="relative min-w-0 flex-1 bg-bg">
            <img
              key={shown.path}
              src={src(shown)}
              alt={shown.note || shown.file}
              draggable={false}
              className="size-full object-contain p-8"
            />
            {refs.length > 1 && (
              <>
                <NavButton side="left" onClick={() => go(-1)} />
                <NavButton side="right" onClick={() => go(1)} />
              </>
            )}
          </div>
          <aside className="flex w-72 shrink-0 flex-col border-l border-line p-5">
            <div className="truncate text-[13px] text-soft" title={shown.file}>
              {shown.file}
            </div>
            <div className="mt-0.5 text-[12px] text-faint">
              {fileSize(shown.size)} · {timeAgo(shown.mtime)}
            </div>
            {shown.link && (
              <button
                onClick={() => backend.openUrl(shown.link!)}
                title={shown.link}
                className="group mt-4 flex h-8 items-center gap-2 rounded-md border border-line px-2.5 text-left text-[12.5px] text-soft transition-colors hover:border-line-strong hover:text-fg"
              >
                <Link2 className="size-3.5 shrink-0 text-faint" />
                <span className="min-w-0 flex-1 truncate">{site(shown.link)}</span>
                <ArrowUpRight className="size-3.5 shrink-0 text-faint group-hover:text-soft" />
              </button>
            )}
            <label className="mt-6 mb-2 text-[11px] font-medium tracking-[0.08em] text-faint uppercase" htmlFor="reference-note">
              Nota
            </label>
            <NoteField key={shown.id} slug={slug} id={shown.id} note={shown.note} />
            <div className="mt-auto flex flex-col gap-0.5 pt-5">
              <Menu
                side="top"
                trigger={
                  <Button variant="ghost" className="justify-start">
                    <FolderInput /> {shown.folder ? `Em ${shown.folder}` : 'Mover para uma pasta'}
                  </Button>
                }
              >
                <MoveItems
                  current={shown.folder}
                  folders={folders}
                  onMove={(to) => {
                    leave()
                    void move(slug, shown.id, to)
                  }}
                  onNew={() => onMoveNew(shown)}
                />
              </Menu>
              <Button variant="ghost" className="justify-start" onClick={() => backend.reveal(shown.path)}>
                <FolderOpen /> Mostrar na pasta
              </Button>
              <Button
                variant="ghost"
                className="justify-start text-danger hover:bg-danger/15 hover:text-danger"
                onClick={() => setTrashing(true)}
              >
                <Trash2 /> Mover para a lixeira
              </Button>
            </div>
          </aside>
          {/* Dentro do popup para o base-ui tratar como dialogo aninhado. */}
          <Confirm
            open={trashing}
            onOpenChange={setTrashing}
            title={`Mover “${shown.file}” para a lixeira?`}
            action="Mover"
            onConfirm={async () => {
              leave()
              await trash(slug, shown)
            }}
          />
        </>
      )}
    </Dialog>
  )
}

function NavButton({ side, onClick }: { side: 'left' | 'right'; onClick: () => void }) {
  return (
    <button
      onClick={onClick}
      aria-label={side === 'left' ? 'Anterior' : 'Próxima'}
      className={cn(
        'absolute inset-y-0 my-auto flex size-9 items-center justify-center rounded-full border border-line bg-panel/85 text-muted transition-colors hover:border-line-strong hover:text-fg [&_svg]:size-4',
        side === 'left' ? 'left-3' : 'right-3',
      )}
    >
      {side === 'left' ? <ChevronLeft /> : <ChevronRight />}
    </button>
  )
}

/** Salva ao sair do campo e ao trocar de imagem ou fechar. */
function NoteField({ slug, id, note }: { slug: string; id: string; note: string }) {
  const [value, setValue] = useState(note)
  const pending = useRef<string | null>(null)
  const save = useRef(() => {
    const text = pending.current
    pending.current = null
    if (text === null) return
    void vault.setReferenceNote(slug, id, text).then(() => refresh(slug))
  }).current
  useEffect(() => save, [save])

  return (
    <textarea
      id="reference-note"
      value={value}
      spellCheck={false}
      onChange={(e) => {
        setValue(e.target.value)
        pending.current = e.target.value
      }}
      onBlur={save}
      placeholder="O que pegar desta imagem: a paleta, o espaçamento, o jeito do menu…"
      className="min-h-32 w-full resize-none rounded-lg border border-line bg-bg px-3 py-2.5 text-[13px] leading-relaxed text-fg outline-none placeholder:text-faint focus:border-line-strong"
    />
  )
}

function LinkDialog({
  open,
  onOpenChange,
  onSubmit,
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
  onSubmit: (url: string) => void
}) {
  const [url, setUrl] = useState('')
  useEffect(() => {
    if (open) setUrl('')
  }, [open])
  const valid = /^https?:\/\/\S+$/.test(url.trim())

  return (
    <Dialog open={open} onOpenChange={onOpenChange} title="Adicionar de um link">
      <form
        onSubmit={(e) => {
          e.preventDefault()
          if (!valid) return
          onSubmit(url.trim())
          onOpenChange(false)
        }}
      >
        <Input autoFocus value={url} onChange={(e) => setUrl(e.target.value)} placeholder="https://…" />
        <p className="mt-2 text-[12px] leading-relaxed text-faint">
          Link de uma imagem ou de uma página, como um pin do Pinterest. Da página vem a imagem de prévia.
        </p>
        <div className="mt-5 flex justify-end gap-2">
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Cancelar
          </Button>
          <Button type="submit" variant="primary" disabled={!valid}>
            Adicionar
          </Button>
        </div>
      </form>
    </Dialog>
  )
}
