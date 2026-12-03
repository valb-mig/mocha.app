import { useEffect, useMemo, useRef, useState } from 'react'
import { ImagePlus, X } from 'lucide-react'
import { cn } from '@/lib/cn'
import { images } from '@/lib/files'

export function Dropzone({ files, onChange }: { files: File[]; onChange: (files: File[]) => void }) {
  const input = useRef<HTMLInputElement>(null)
  const [dragging, setDragging] = useState(false)
  const add = useRef<(more: File[]) => void>(() => {})
  add.current = (more) => {
    if (more.length) onChange([...files, ...more])
  }

  const previews = useMemo(() => files.map((f) => URL.createObjectURL(f)), [files])
  useEffect(() => () => previews.forEach((url) => URL.revokeObjectURL(url)), [previews])

  useEffect(() => {
    const over = (e: DragEvent) => {
      e.preventDefault()
      setDragging(true)
    }
    const leave = (e: DragEvent) => !e.relatedTarget && setDragging(false)
    const drop = (e: DragEvent) => {
      e.preventDefault()
      setDragging(false)
      add.current(images(e.dataTransfer?.files))
    }
    const paste = (e: ClipboardEvent) => {
      const pasted = images(e.clipboardData?.files)
      if (!pasted.length) return
      e.preventDefault()
      add.current(pasted)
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
      {!files.length && 'Imagens de inspiração'}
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
          add.current(images(e.target.files))
          e.target.value = ''
        }}
      />
      {files.length ? (
        <div className="grid max-h-60 grid-cols-4 gap-2 overflow-y-auto">
          {previews.map((url, i) => (
            <div key={url} className="group relative aspect-square overflow-hidden rounded-lg border border-line bg-bg">
              <img src={url} alt="" className="size-full object-cover" />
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
