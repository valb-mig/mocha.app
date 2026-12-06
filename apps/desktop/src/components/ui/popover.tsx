import { Popover as P } from '@base-ui/react/popover'
import type { ReactElement, ReactNode } from 'react'
import { cn } from '@/lib/cn'

/** Caixa que abre no clique, no mesmo visual dos menus. */
export function Popover({
  trigger,
  children,
  align = 'end',
  side = 'bottom',
  className,
}: {
  trigger: ReactElement
  children: ReactNode
  align?: 'start' | 'center' | 'end'
  side?: 'top' | 'bottom' | 'left' | 'right'
  className?: string
}) {
  return (
    <P.Root>
      <P.Trigger render={trigger} />
      <P.Portal>
        <P.Positioner side={side} align={align} sideOffset={6} className="z-[60] outline-none">
          <P.Popup
            className={cn(
              'origin-(--transform-origin) rounded-lg border border-line-strong bg-raised shadow-xl shadow-black/40 outline-none transition-[opacity,transform] duration-100 data-[ending-style]:scale-[0.97] data-[ending-style]:opacity-0 data-[starting-style]:scale-[0.97] data-[starting-style]:opacity-0',
              className,
            )}
          >
            {children}
          </P.Popup>
        </P.Positioner>
      </P.Portal>
    </P.Root>
  )
}
