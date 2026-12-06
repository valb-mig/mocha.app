import { useEffect, useRef, useState } from 'react'
import { ImagePlus, X } from 'lucide-react'
import { decodeEntities } from '@mocha/core'
import { cn } from '@/lib/cn'
import { images, preview } from '@/lib/files'

const isTyping = (el: EventTarget | null) =>
  el instanceof HTMLElement && !!el.closest('input, textarea, [contenteditable], .cm-editor')

const httpUrl = (text?: string) => (text && /^https?:\/\/\S+$/.test(text.trim()) ? text.trim() : undefined)

/**
 * Imagem arrastada do navegador: o `<img>` do HTML arrastado vale mais que o
 * link, que costuma ser a pagina em volta dela (um pin, um post).
 */
function droppedUrl(data: DataTransfer): { url: string; link?: string } | null {
  const uri = httpUrl(data.getData('text/uri-list').split(/\r?\n/).find((l) => l && !l.startsWith('#')))
  const img = /<img\b[^>]*?\ssrc\s*=\s*["']([^"']+)["']/i.exec(data.getData('text/html'))?.[1]
  const src = httpUrl(img && decodeEntities(img))
  if (src) return { url: src, link: uri !== src ? uri : undefined }
  return uri ? { url: uri } : null
}

/**
 * Imagens soltas em qualquer ponto da janela ou coladas; com `onUrl`, tambem
 * links (de imagem ou de pagina) arrastados do navegador ou colados. Devolve se
 * ha algo sendo arrastado. Quem trata o evento antes (o editor) fica com ele.
 */
export function useImageDrop(onImages: (files: File[]) => void, onUrl?: (url: string, link?: string) => void): boolean {
  const [dragging, setDragging] = useState(false)
  const handler = useRef(onImages)
  handler.current = onImages
  const urlHandler = useRef(onUrl)
  urlHandler.current = onUrl

  useEffect(() => {
    const over = (e: DragEvent) => {
      e.preventDefault()
      const types = e.dataTransfer?.types ?? []
      if (types.includes('Files') || (urlHandler.current && types.includes('text/uri-list'))) setDragging(true)
    }
    const leave = (e: DragEvent) => !e.relatedTarget && setDragging(false)
    const drop = (e: DragEvent) => {
      setDragging(false)
      if (e.defaultPrevented || !e.dataTransfer) return
      e.preventDefault()
      const dropped = images(e.dataTransfer.files)
      if (dropped.length) return handler.current(dropped)
      const link = urlHandler.current && droppedUrl(e.dataTransfer)
      if (link) urlHandler.current?.(link.url, link.link)
    }
    const paste = (e: ClipboardEvent) => {
      if (e.defaultPrevented) return
      const pasted = images(e.clipboardData?.files)
      if (pasted.length) {
        e.preventDefault()
        return handler.current(pasted)
      }
      const url = urlHandler.current && !isTyping(e.target) ? httpUrl(e.clipboardData?.getData('text/plain')) : undefined
      if (!url) return
      e.preventDefault()
      urlHandler.current?.(url)
    }
    window.addEventListener('dragover', over)
    window.addEventListener('dragleave', leave)
    window.addEventListener('drop', drop)
    window.addEventListener('paste', paste)
    return () => {
      window.removeEventListener('dragover', over)
      window.removeEventListener('dragleave', leave)
      window.removeEventListener('drop', drop)
      window.removeEventListener('paste', paste)
    }
  }, [])

  return dragging
}

/** Previas pequenas, uma imagem por vez, para nao segurar varias fotos decodificadas juntas. */
function usePreviews(files: File[]): Map<File, string> {
  const [urls, setUrls] = useState(() => new Map<File, string>())
  const made = useRef(new Map<File, string>())

  useEffect(() => {
    let cancelled = false
    for (const [file, url] of made.current) {
      if (files.includes(file)) continue
      URL.revokeObjectURL(url)
      made.current.delete(file)
    }
    setUrls(new Map(made.current))
    void (async () => {
      for (const file of files) {
        if (made.current.has(file)) continue
        const url = await preview(file)
        if (cancelled) return URL.revokeObjectURL(url)
        made.current.set(file, url)
        setUrls(new Map(made.current))
      }
    })()
    return () => {
      cancelled = true
    }
  }, [files])

  useEffect(() => () => made.current.forEach((url) => URL.revokeObjectURL(url)), [])
  return urls
}

export function Dropzone({ files, onChange }: { files: File[]; onChange: (files: File[]) => void }) {
  const input = useRef<HTMLInputElement>(null)
  const add = (more: File[]) => {
    if (more.length) onChange([...files, ...more])
  }
  const dragging = useImageDrop(add)

  const previews = usePreviews(files)

  const pick = (
    <button
      type="button"
      onClick={() => input.current?.click()}
      aria-label="Adicionar imagens"
      className={cn(
        'flex items-center justify-center rounded-lg border border-dashed text-faint transition-colors hover:border-line-strong hover:text-soft',
        dragging ? 'border-accent text-accent-strong' : 'border-line',
        files.length ? 'aspect-square' : 'h-24 w-full gap-2 text-[12.5px]',
      )}
    >
      <ImagePlus className="size-4" />
      {!files.length && 'Imagens de referência'}
    </button>
  )

  return (
    <div className="mt-3">
      <input
        ref={input}
        type="file"
        accept="image/*"
        multiple
        hidden
        onChange={(e) => {
          add(images(e.target.files))
          e.target.value = ''
        }}
      />
      {files.length ? (
        <div className="grid max-h-60 grid-cols-4 gap-2 overflow-y-auto">
          {files.map((file, i) => (
            <div key={i} className="group relative aspect-square overflow-hidden rounded-lg border border-line bg-bg">
              {previews.get(file) && <img src={previews.get(file)} alt="" className="size-full object-cover" />}
              <button
                type="button"
                onClick={() => onChange(files.filter((_, j) => j !== i))}
                aria-label="Remover"
                className="absolute top-1 right-1 flex size-5 items-center justify-center rounded-md bg-bg/80 text-soft opacity-0 transition-opacity group-hover:opacity-100 hover:text-fg [&_svg]:size-3"
              >
                <X />
              </button>
            </div>
          ))}
          {pick}
        </div>
      ) : (
        pick
      )}
    </div>
  )
}
