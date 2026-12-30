import { z } from 'zod'

/**
 * `app`: aplicacao, telas em desktop, tablet e celular. `piece`: peca unica
 * (logo, icone, cartaz), um arquivo em `assets/` apresentado em pranchas.
 */
export const IdeaKindSchema = z.enum(['app', 'piece'])
export type IdeaKind = z.infer<typeof IdeaKindSchema>

export const IdeaMetaSchema = z.object({
  name: z.string().min(1),
  /** Sem o campo, aplicacao: as ideias de antes continuam como eram. */
  kind: IdeaKindSchema.default('app'),
  createdAt: z.string(),
  updatedAt: z.string(),
  /** Ordem dos topicos do briefing (titulo = nome do arquivo sem `.md`). */
  topics: z.array(z.string()).default([]),
})
export type IdeaMeta = z.infer<typeof IdeaMetaSchema>

export const ReferenceMetaSchema = z.object({
  note: z.string().optional().describe('o que aproveitar da imagem'),
  link: z.string().optional().describe('pagina de onde a imagem veio'),
})
export type ReferenceMeta = z.infer<typeof ReferenceMetaSchema>

/** `referencias/[pasta/]referencias.json`: nome do arquivo -> nota e link. */
export const ReferencesMetaSchema = z.record(z.string(), ReferenceMetaSchema)
export type ReferencesMeta = z.infer<typeof ReferencesMetaSchema>

export const ScreenStatusSchema = z.enum(['chosen', 'discarded'])
export type ScreenStatus = z.infer<typeof ScreenStatusSchema>

export const ScreenMetaSchema = z.object({
  group: z.string().min(1).optional(),
  status: ScreenStatusSchema.optional(),
})
export type ScreenMeta = z.infer<typeof ScreenMetaSchema>

export const BlendMetaSchema = z.object({
  createdAt: z.string(),
  /** Versao de onde esta foi copiada. */
  basedOn: z.number().int().positive().optional(),
  screens: z.record(z.string(), ScreenMetaSchema).optional(),
})
export type BlendMeta = z.infer<typeof BlendMetaSchema>

const named = { name: z.string().min(1) }

export const ColorTokenSchema = z.object({
  ...named,
  value: z.string().min(1).describe('qualquer cor CSS: #hex, rgb(), oklch()...'),
  group: z.string().optional().describe('agrupa na aba Paleta, ex: "base", "acento", "estado"'),
})

export const FontTokenSchema = z.object({
  ...named,
  family: z.string().min(1).describe('nome da familia, ex: "Fraunces"'),
  fallback: z.string().optional().describe('ex: "serif", "system-ui, sans-serif"'),
  weights: z.array(z.number().int()).optional(),
  source: z
    .enum(['google', 'local', 'system'])
    .optional()
    .describe('google: importa do Google Fonts; local: arquivo em assets/fonts; system: nao importa nada'),
  sample: z.string().optional().describe('frase de amostra na aba Fontes'),
})

export const SizeTokenSchema = z.object({ ...named, value: z.string().min(1) })

export const TokensSchema = z.object({
  colors: z.array(ColorTokenSchema).default([]),
  fonts: z.array(FontTokenSchema).default([]),
  radii: z.array(SizeTokenSchema).default([]),
  spacing: z.array(SizeTokenSchema).default([]),
  shadows: z.array(SizeTokenSchema).default([]),
  durations: z.array(SizeTokenSchema).optional(),
  easings: z.array(SizeTokenSchema).optional(),
  icons: z
    .string()
    .regex(/^[a-z0-9-]+$/)
    .optional()
    .describe('biblioteca de icones: prefixo do Iconify, ex: "mdi", "lucide", "tabler"'),
})
export type Tokens = z.infer<typeof TokensSchema>
export type ColorToken = z.infer<typeof ColorTokenSchema>
export type FontToken = z.infer<typeof FontTokenSchema>
export type SizeToken = z.infer<typeof SizeTokenSchema>

export interface IdeaSummary {
  slug: string
  name: string
  createdAt: string
  updatedAt: string
  kind: IdeaKind
  topicCount: number
  versions: number[]
  /** Tela usada de capa: a primeira da versao mais nova. `updatedAt` muda quando a versao muda. */
  cover: { version: number; path: string; updatedAt: number } | null
}

export interface Topic {
  title: string
  path: string
  mtime: number
}

export interface Reference {
  /** Caminho dentro de `referencias/`: `foto.jpg` ou `Checkout/foto.jpg`. */
  id: string
  file: string
  /** Pasta em `referencias/`; vazio para as que estao fora de pasta. */
  folder: string
  path: string
  note: string
  link?: string
  size: number
  mtime: number
}

/** Uma pasta do quadro: um contexto (checkout, tipografia, concorrentes...). */
export interface ReferenceFolder {
  name: string
  path: string
  count: number
  /** As mais novas, para a capa. */
  covers: Reference[]
}

export const DeviceSchema = z.enum(['desktop', 'tablet', 'mobile'])
export type Device = z.infer<typeof DeviceSchema>

/** Largura e altura de cada dispositivo do visor, em px CSS. */
export const DEVICES: Record<Device, { width: number; height: number }> = {
  desktop: { width: 1440, height: 900 },
  tablet: { width: 834, height: 1194 },
  mobile: { width: 390, height: 844 },
}

export const CommentElementSchema = z.object({
  tag: z.string(),
  classes: z.array(z.string()).default([]),
  text: z.string().default(''),
})

/**
 * Comentario de revisao: uma area marcada numa tela e o que corrigir nela. Fica
 * em `blends/vN/comentarios.json`, na versao comentada.
 */
export const CommentSchema = z.object({
  id: z.string(),
  /** Arquivo da tela, relativo a pasta da versao. */
  screen: z.string(),
  device: DeviceSchema,
  /** Em px CSS do documento da tela (com a rolagem), na largura do dispositivo. */
  /** Px do conteudo que rola; `fixed`: num pedaco que nao rola (cabecalho fixo, painel lateral), px da janela. */
  area: z.object({ x: z.number(), y: z.number(), width: z.number(), height: z.number(), fixed: z.boolean().optional() }),
  text: z.string(),
  /** O que esta sob a area: o menor elemento que a contem e o que ha dentro dela. */
  /** O que estava sob a area: o menor elemento que a cobre (seletor e texto) e o que ha dentro dela. */
  target: z.object({ selector: z.string(), text: z.string().default(''), elements: z.array(CommentElementSchema) }).optional(),
  createdAt: z.string(),
  resolvedAt: z.string().optional(),
  /** O que o agente fez, ao resolver. */
  answer: z.string().optional(),
})
export type Comment = z.infer<typeof CommentSchema>
export const CommentsSchema = z.array(CommentSchema)

export interface Screen {
  file: string
  title: string
  path: string
  group: string
  label: string
  status?: ScreenStatus
  fresh: boolean
  updatedAt: number
}

export interface Asset {
  file: string
  path: string
  ext: string
  size: number
}

export interface BlendVersion {
  version: number
  title?: string
  path: string
  createdAt: string
  basedOn?: number
  screens: Screen[]
  updatedAt: number
}

export interface IdeaMatch {
  slug: string
  name: string
  score: number
  /** Onde bateu, quando nao foi no nome. */
  hit?: string
}
