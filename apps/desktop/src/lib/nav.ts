import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import type { Device } from './device'

export type Route = { name: 'ideas' } | { name: 'idea'; slug: string }

export interface OpenBlend {
  version?: number
  screen?: string
  /** Arquivo em `componentes/`. */
  component?: string
  /** Comentario de revisao em foco. */
  comment?: string
  tab: BlendTab
}

export type BlendTab = 'screens' | 'components' | 'palette' | 'fonts' | 'icons' | 'tokens' | 'assets' | 'notes'

interface IdeaUi {
  topic?: string
  /** Quadro de referencias no lugar do topico. */
  references?: boolean
  /** Pasta aberta no quadro; vazia e a raiz. */
  referencesFolder?: string
  blend?: OpenBlend
  expanded?: boolean
  device?: Device
  /** Modo de revisao no visor: marcar areas e comentar. */
  review?: boolean
  listHidden?: boolean
}

interface Nav {
  route: Route
  ui: Record<string, IdeaUi>
  openIdea(slug: string): void
  goHome(): void
  patchUi(slug: string, patch: Partial<IdeaUi>): void
}

export const useNav = create<Nav>()(
  persist(
    (set) => ({
      route: { name: 'ideas' },
      ui: {},
      openIdea: (slug) => set({ route: { name: 'idea', slug } }),
      goHome: () => set({ route: { name: 'ideas' } }),
      patchUi: (slug, patch) => set((s) => ({ ui: { ...s.ui, [slug]: { ...s.ui[slug], ...patch } } })),
    }),
    {
      name: 'mocha:nav',
      // A rota volta para a lista: abrir direto numa ideia apagada por fora
      // daria tela de erro na primeira coisa que o usuario ve.
      partialize: (s) => ({ ui: s.ui }),
      version: 1,
      migrate: (persisted) => {
        const { ui = {} } = persisted as { ui?: Record<string, IdeaUi> }
        return {
          ui: Object.fromEntries(
            Object.entries(ui).map(([slug, idea]) => [slug, { ...idea, blend: idea.blend && { ...idea.blend, version: undefined } }]),
          ),
        }
      },
    },
  ),
)

export const useIdeaUi = (slug: string) => useNav((s) => s.ui[slug] ?? EMPTY)
const EMPTY: IdeaUi = {}
