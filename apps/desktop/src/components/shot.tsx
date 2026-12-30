import { useState, type ReactNode } from 'react'
import { backend } from '@/lib/backend'
import { cn } from '@/lib/cn'
import { Skeleton } from './ui/skeleton'

export function Shot({ path, stamp, fallback, className }: { path: string; stamp: number; fallback: ReactNode; className?: string }) {
  const src = `${backend.fileUrl(path)}?capa&v=${Math.round(stamp)}`
  return <Image key={src} src={src} fallback={fallback} className={className} />
}

function Image({ src, fallback, className }: { src: string; fallback: ReactNode; className?: string }) {
  const [state, setState] = useState<'loading' | 'ok' | 'failed'>('loading')
  if (state === 'failed') return fallback
  return (
    <div className={cn('relative aspect-[16/10] bg-raised', className)}>
      <img
        src={src}
        alt=""
        loading="lazy"
        decoding="async"
        draggable={false}
        onLoad={() => setState('ok')}
        onError={() => setState('failed')}
        className={cn('absolute inset-0 size-full object-cover object-top', state !== 'ok' && 'invisible')}
      />
      {state === 'loading' && <Skeleton className="absolute inset-0 rounded-none" />}
    </div>
  )
}
