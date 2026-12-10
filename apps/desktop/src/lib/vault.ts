import { QueryClient, useQuery } from '@tanstack/react-query'
import { create } from 'zustand'
import { Vault, blendDir, slugFromPath } from '@mocha/core'
import { backend } from './backend'

export const vault = new Vault(backend.fs)

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: { staleTime: Infinity, retry: false, refetchOnWindowFocus: false },
  },
})

// Chaves: tudo de uma ideia comeca com ['idea', slug], e assim um evento do
// watcher invalida a ideia inteira de uma vez.
export const keys = {
  ideas: ['ideas'] as const,
  idea: (slug: string) => ['idea', slug] as const,
  topics: (slug: string) => ['idea', slug, 'topics'] as const,
  /** Sem `folder`, as de todas as pastas; `''` e a raiz. */
  references: (slug: string, folder?: string) => ['idea', slug, 'references', folder ?? '*'] as const,
  referenceFolders: (slug: string) => ['idea', slug, 'referenceFolders'] as const,
  blends: (slug: string) => ['idea', slug, 'blends'] as const,
  tokens: (slug: string, v: number) => ['idea', slug, 'blend', v, 'tokens'] as const,
  components: (slug: string, v: number) => ['idea', slug, 'blend', v, 'components'] as const,
  parts: (slug: string, v: number) => ['idea', slug, 'blend', v, 'parts'] as const,
  icons: (slug: string, v: number) => ['idea', slug, 'blend', v, 'icons'] as const,
  coherence: (slug: string, v: number) => ['idea', slug, 'blend', v, 'coherence'] as const,
  comments: (slug: string, v: number) => ['idea', slug, 'blend', v, 'comments'] as const,
  assets: (slug: string, v: number) => ['idea', slug, 'blend', v, 'assets'] as const,
}

export const useIdeas = () => useQuery({ queryKey: keys.ideas, queryFn: () => vault.listIdeas() })
export const useIdea = (slug: string) => useQuery({ queryKey: keys.idea(slug), queryFn: () => vault.getIdea(slug) })
export const useTopics = (slug: string) =>
  useQuery({ queryKey: keys.topics(slug), queryFn: () => vault.listTopics(slug) })
export const useReferences = (slug: string, folder?: string) =>
  useQuery({ queryKey: keys.references(slug, folder), queryFn: () => vault.listReferences(slug, folder) })
export const useReferenceFolders = (slug: string) =>
  useQuery({ queryKey: keys.referenceFolders(slug), queryFn: () => vault.listReferenceFolders(slug) })
export const useBlends = (slug: string) =>
  useQuery({ queryKey: keys.blends(slug), queryFn: () => vault.listBlends(slug) })
export const useTokens = (slug: string, v: number) =>
  useQuery({ queryKey: keys.tokens(slug, v), queryFn: () => vault.readTokens(slug, v) })
export const useComponents = (slug: string, v: number) =>
  useQuery({ queryKey: keys.components(slug, v), queryFn: () => vault.listComponents(slug, v) })
export const useParts = (slug: string, v: number) =>
  useQuery({ queryKey: keys.parts(slug, v), queryFn: () => vault.listParts(slug, v) })
export const useIcons = (slug: string, v: number) =>
  useQuery({ queryKey: keys.icons(slug, v), queryFn: () => vault.listIcons(slug, v) })
export const useCoherence = (slug: string, v: number) =>
  useQuery({ queryKey: keys.coherence(slug, v), queryFn: () => vault.checkBlend(slug, v) })
export const useComments = (slug: string, v: number) =>
  useQuery({ queryKey: keys.comments(slug, v), queryFn: () => vault.listComments(slug, v) })
export const useBlendAssets = (slug: string, v: number) =>
  useQuery({ queryKey: keys.assets(slug, v), queryFn: () => vault.listBlendAssets(slug, v) })

/**
 * Contador por pasta de versao: cada mudanca la dentro troca a URL dos iframes
 * e recarrega o blend na tela, inclusive quando quem escreveu foi um agente.
 */
interface Ticks {
  ticks: Record<string, number>
  bump(dirs: string[]): void
}
export const useTicks = create<Ticks>((set) => ({
  ticks: {},
  bump: (dirs) =>
    set((s) => {
      const ticks = { ...s.ticks }
      for (const d of dirs) ticks[d] = (ticks[d] ?? 0) + 1
      return { ticks }
    }),
}))

export const useBlendTick = (slug: string, version: number) =>
  useTicks((s) => s.ticks[blendDir(slug, version)] ?? 0)

type Listener = (paths: string[]) => void
const listeners = new Set<Listener>()

/** Para quem precisa do caminho exato (o editor, para recarregar o arquivo aberto). */
export function onVaultChange(cb: Listener) {
  listeners.add(cb)
  return () => void listeners.delete(cb)
}

/** Arquivos da versao que nao aparecem nas telas. */
const QUIET = /^ideias\/[^/]+\/blends\/v\d+\/(comentarios\.json|notas\.md|blend\.json)$/

export function startVaultSync() {
  return backend.onChange((paths) => {
    const slugs = new Set<string>()
    const dirs = new Set<string>()
    const generated = new Map<string, { slug: string; version: number; tokens: boolean; components: boolean; parts: boolean }>()
    for (const p of paths) {
      const slug = slugFromPath(p)
      if (slug) slugs.add(slug)
      const m = /^(ideias\/[^/]+\/blends\/v\d+)(\/|$)/.exec(p)
      // Comentar ou anotar nao muda a tela: recarregar perderia a rolagem da revisao.
      if (m?.[1] && !QUIET.test(p)) dirs.add(m[1])
      // Agente que escreve direto no disco nao regenera os gerados: o app regenera.
      const g = /^ideias\/([^/]+)\/blends\/v(\d+)\/(tokens\.json$|icones\/|componentes\/|partes\/)/.exec(p)
      if (g) {
        const key = `${g[1]}/${g[2]}`
        const entry = generated.get(key) ?? { slug: g[1]!, version: Number(g[2]), tokens: false, components: false, parts: false }
        if (g[3] === 'tokens.json' || g[3] === 'icones/') entry.tokens = true
        else if (g[3] === 'partes/') entry.parts = true
        else entry.components = true
        generated.set(key, entry)
      }
    }
    for (const g of generated.values()) {
      // JSON pela metade ou HTML invalido no meio de uma escrita: fica para o proximo evento.
      if (g.tokens) void vault.buildTokensCss(g.slug, g.version).catch(() => {})
      if (g.components) void vault.buildComponents(g.slug, g.version).catch(() => {})
      if (g.parts) void vault.buildParts(g.slug, g.version).catch(() => {})
    }
    if (slugs.size || paths.some((p) => p === 'ideias')) {
      void queryClient.invalidateQueries({ queryKey: keys.ideas })
    }
    for (const slug of slugs) void queryClient.invalidateQueries({ queryKey: keys.idea(slug) })
    if (dirs.size) useTicks.getState().bump([...dirs])
    for (const l of listeners) l(paths)
  })
}
