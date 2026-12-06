import { TriangleAlert } from 'lucide-react'
import type { CoherenceIssue } from '@mocha/core'
import { FramePreview } from '@/components/frame-preview'
import { Popover } from '@/components/ui/popover'
import { Skeleton } from '@/components/ui/skeleton'
import { cn } from '@/lib/cn'
import type { OpenBlend } from '@/lib/nav'
import { useCoherence, useComponents } from '@/lib/vault'

const KIND: Record<CoherenceIssue['kind'], string> = {
  visual: 'estilo',
  cor: 'cor',
  classe: 'classe',
  elemento: 'controle',
  link: 'link',
  componente: 'componente',
}

/**
 * Avisos de coerencia de um arquivo: o que foge de "tela arruma, componente
 * pinta". Some quando nao ha nada.
 */
export function IssuesButton({ issues }: { issues: CoherenceIssue[] }) {
  if (!issues.length) return null
  return (
    <Popover
      className="w-[380px] p-1"
      trigger={
        <button className="flex h-7 shrink-0 items-center gap-1.5 rounded-md px-2 text-[12px] text-accent-strong transition-colors hover:bg-raised [&_svg]:size-3.5">
          <TriangleAlert />
          {issues.length === 1 ? '1 aviso' : `${issues.length} avisos`}
        </button>
      }
    >
      <div className="max-h-72 overflow-y-auto">
        {issues.map((i, n) => (
          <div key={n} className="flex gap-2.5 rounded-md px-2 py-1.5 text-[12.5px] leading-snug">
            <span className="w-9 shrink-0 pt-px text-right font-mono text-[11px] text-faint">{i.line}</span>
            <span className="min-w-0 text-soft">
              {i.message}
              <span className="ml-1.5 font-mono text-[10.5px] text-faint">{KIND[i.kind]}</span>
            </span>
          </div>
        ))}
      </div>
      <p className="mt-1 border-t border-line px-2 pt-2 pb-1.5 text-[11.5px] text-faint">
        O agente resolve com <span className="font-mono text-muted">verificar_blend</span>.
      </p>
    </Popover>
  )
}

/** Cada componente da versao como vitrine: as variantes com o nome em cima. */
export function ComponentsTab({
  slug,
  version,
  open,
  tick,
  onChange,
}: {
  slug: string
  version: number
  open: OpenBlend
  tick: number
  onChange: (open: OpenBlend) => void
}) {
  const { data: components, isPending } = useComponents(slug, version)
  const { data: issues = [] } = useCoherence(slug, version)
  const current = components?.find((c) => c.file === open.component) ?? components?.[0]
  const own = (file: string) => issues.filter((i) => i.file === `componentes/${file}`)

  if (isPending) {
    return (
      <div className="flex-1 p-3">
        <Skeleton className="h-full w-full rounded-lg" />
      </div>
    )
  }
  if (!components?.length || !current) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center gap-3 px-8 pb-10 text-center">
        <p className="font-serif text-[19px] font-medium text-fg">Sem componentes nesta versão</p>
        <p className="max-w-sm text-muted">
          As telas desenham tudo sozinhas. Peça ao agente uma versão nova que extraia os componentes em{' '}
          <span className="font-mono text-[12.5px] text-soft">componentes/</span>: botão, campo, caixa, alerta…
        </p>
      </div>
    )
  }

  // Lista na vertical: sao dezenas de componentes, e uma fileira rolando para o
  // lado escondia os nomes sob a barra sobreposta do WebKitGTK. O pr-3 deixa a
  // barra vertical fora do texto.
  return (
    <div className="flex min-h-0 flex-1">
      <nav aria-label="Componentes" className="flex w-44 shrink-0 flex-col gap-px overflow-y-auto border-r border-line py-3 pr-3 pl-2">
        <span className="px-2.5 pb-1.5 text-[11px] font-medium tracking-[0.08em] text-faint uppercase">
          {components.length} componentes
        </span>
        {components.map((c) => (
          <button
            key={c.file}
            onClick={() => onChange({ ...open, component: c.file })}
            className={cn(
              'flex h-7 shrink-0 items-center gap-2 rounded-md px-2.5 text-left text-[12.5px] transition-colors',
              c.file === current.file ? 'bg-hover text-fg' : 'text-muted hover:bg-raised hover:text-soft',
            )}
          >
            <span className="truncate">{c.name}</span>
            {own(c.file).length > 0 && <span className="ml-auto size-1.5 shrink-0 rounded-full bg-accent-strong" />}
          </button>
        ))}
      </nav>
      <div className="flex min-w-0 flex-1 flex-col">
        {/* As classes ficam com o agente (ler_blend, verificar_blend); aqui, so o que serve a quem olha. */}
        <div className="flex shrink-0 items-start gap-3 px-4 pt-3">
          <p className="min-w-0 flex-1 text-[12.5px] leading-relaxed text-muted">{current.description || 'Sem descrição'}</p>
          <IssuesButton issues={own(current.file)} />
        </div>
        <div className="min-h-0 flex-1 p-3">
          <div className="h-full overflow-hidden rounded-lg border border-line bg-bg">
            <FramePreview
              key={current.file}
              path={current.path}
              title={current.name}
              tick={tick}
              mode="actual"
              className="h-full w-full"
            />
          </div>
        </div>
      </div>
    </div>
  )
}
