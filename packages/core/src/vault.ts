import { basename, extname, joinPath, safeJoin, type Entry, type VaultFs } from './fs.ts'
import {
  IDEAS_DIR,
  IMAGE_EXTS,
  FONT_EXTS,
  TRASH_DIR,
  blendAssetsDir,
  blendDir,
  blendMetaPath,
  blendsDir,
  commentsPath,
  componentsCssPath,
  componentsDir,
  iconsDir,
  partsDir,
  partsJsPath,
  briefingAssetsDir,
  briefingDir,
  ideaDir,
  ideaMetaPath,
  notesPath,
  parseVersionDir,
  referencesDir,
  referencesMetaPath,
  tokensCssPath,
  tokensPath,
  topicPath,
} from './paths.ts'
import {
  BlendMetaSchema,
  CommentsSchema,
  IdeaMetaSchema,
  ReferencesMetaSchema,
  TokensSchema,
  type Asset,
  type BlendMeta,
  type BlendVersion,
  type Comment,
  type IdeaKind,
  type IdeaMatch,
  type IdeaMeta,
  type IdeaSummary,
  type Reference,
  type ReferenceFolder,
  type ReferenceMeta,
  type ReferencesMeta,
  type Screen,
  type ScreenStatus,
  type Tokens,
  type Topic,
} from './schema.ts'
import { normalize, safeFileName, slugify, uniqueName } from './slug.ts'
import { EMPTY_TOKENS, iconVar, tokensToCss } from './tokens.ts'
import { checkIcons, iconName, type Icon } from './icons.ts'
import { checkPart, checkPartUse, parsePart, partsToJs, type PartInfo } from './parts.ts'
import {
  STARTER_COMPONENTS,
  STARTER_PIECE_COMPONENTS,
  STARTER_TOKENS,
  blankScreen,
  starterPiece,
  starterPieceSvg,
  starterScreen,
} from './template.ts'
import {
  checkComponent,
  checkScreen,
  componentOrder,
  componentsToCss,
  parseComponent,
  type CoherenceIssue,
  type ComponentInfo,
} from './components.ts'
import { decodeEntities, fetchReference, type HttpGet } from './web.ts'
import { notesTitle, screenName } from './screens.ts'

const now = () => new Date().toISOString()
const parseJson = (text: string): unknown => {
  try {
    return JSON.parse(text)
  } catch {
    return null
  }
}
const stamp = () => now().replace(/[:.]/g, '-')
const DEFAULT_TOPIC = 'Visão geral'
const SHARED = ['tokens.css', 'componentes.css', 'partes.js']

export interface ScreenChange {
  file: string
  group?: string | null
  status?: ScreenStatus | null
}

interface TextFile {
  name: string
  path: string
  text: string
}

export interface Upload {
  name: string
  data: Uint8Array
}

/** Nota e link da imagem e a pasta do quadro (pelo nome; a que falta e criada). */
export type AddReferenceOptions = ReferenceMeta & { folder?: string }

/** `foto.jpg` ou `Pasta/foto.jpg` -> pasta e arquivo; recusa o que saia de `referencias/`. */
export function splitReference(id: string): { folder: string; file: string } {
  const parts = id.split('/')
  const file = parts.pop() ?? ''
  const folder = parts.join('/')
  if (parts.length > 1 || [file, folder].some((p) => p === '..' || p === '.' || p.includes('\\')) || !file) {
    throw new Error(`referencia invalida: ${id}`)
  }
  return { folder, file }
}

export interface RecursiveFile {
  /** relativo a pasta listada */
  file: string
  path: string
  size: number
  mtime: number
}

export class Vault {
  readonly fs: VaultFs
  private texts = new Map<string, { stamp: string; text: string }>()

  constructor(fs: VaultFs) {
    this.fs = fs
  }

  private async read(path: string, entry: Entry): Promise<string> {
    const stamp = `${entry.mtime}:${entry.size}`
    const hit = this.texts.get(path)
    if (hit?.stamp === stamp) return hit.text
    const text = await this.fs.readText(path)
    this.texts.set(path, { stamp, text })
    return text
  }

  private async files(dir: string, ext: string): Promise<TextFile[]> {
    const entries = (await this.fs.list(dir)).filter((e) => !e.dir && extname(e.name) === ext)
    return Promise.all(
      entries.map(async (e) => {
        const path = joinPath(dir, e.name)
        return { name: e.name, path, text: await this.read(path, e) }
      }),
    )
  }

  async init(): Promise<void> {
    await this.fs.mkdir(IDEAS_DIR)
  }

  // ---------------------------------------------------------------- ideias

  async listIdeas(): Promise<IdeaSummary[]> {
    const entries = await this.fs.list(IDEAS_DIR)
    const ideas = await Promise.all(
      entries
        .filter((e) => e.dir && !e.name.startsWith('.'))
        .map((e) => this.getIdea(e.name).catch(() => null)),
    )
    return ideas
      .filter((i): i is IdeaSummary => i !== null)
      .sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
  }

  async getIdea(slug: string): Promise<IdeaSummary> {
    const [meta, topics, blends] = await Promise.all([
      this.readMeta(slug),
      this.listTopics(slug),
      this.listBlends(slug),
    ])
    // Agente que edita os arquivos direto nao mexe no ideia.json, entao a data
    // de edicao tambem olha o disco.
    const mtimes = [...topics.map((t) => t.mtime), ...blends.map((b) => b.updatedAt)]
    const diskUpdated = mtimes.length ? new Date(Math.max(...mtimes)).toISOString() : meta.updatedAt
    const latest = blends[0]
    const first = latest?.screens.find((s) => s.status !== 'discarded') ?? latest?.screens[0]
    return {
      slug,
      name: meta.name,
      createdAt: meta.createdAt,
      updatedAt: diskUpdated > meta.updatedAt ? diskUpdated : meta.updatedAt,
      kind: meta.kind,
      topicCount: topics.length,
      versions: blends.map((b) => b.version),
      cover: latest && first ? { version: latest.version, path: first.path, updatedAt: latest.updatedAt } : null,
    }
  }

  async readMeta(slug: string): Promise<IdeaMeta> {
    const path = ideaMetaPath(slug)
    if (!(await this.fs.exists(path))) {
      if (!(await this.fs.exists(ideaDir(slug)))) throw new Error(`ideia nao encontrada: ${slug}`)
      const t = now()
      return { name: slug, kind: 'app', createdAt: t, updatedAt: t, topics: [] }
    }
    const parsed = IdeaMetaSchema.safeParse(JSON.parse(await this.fs.readText(path)))
    if (!parsed.success) throw new Error(`ideia.json invalido em ${slug}`)
    return parsed.data
  }

  private async writeMeta(slug: string, meta: IdeaMeta): Promise<void> {
    await this.fs.writeText(ideaMetaPath(slug), JSON.stringify(meta, null, 2) + '\n')
  }

  private async patchMeta(slug: string, patch: (m: IdeaMeta) => IdeaMeta): Promise<IdeaMeta> {
    const meta = patch(await this.readMeta(slug))
    meta.updatedAt = now()
    await this.writeMeta(slug, meta)
    return meta
  }

  async createIdea(name: string, kind: IdeaKind = 'app'): Promise<IdeaSummary> {
    const clean = name.trim() || 'Nova ideia'
    const taken = new Set((await this.fs.list(IDEAS_DIR)).map((e) => e.name))
    const slug = uniqueName(slugify(clean), taken, '-')
    const t = now()
    await this.writeMeta(slug, { name: clean, kind, createdAt: t, updatedAt: t, topics: [DEFAULT_TOPIC] })
    await this.fs.writeText(topicPath(slug, DEFAULT_TOPIC), '')
    await this.fs.mkdir(blendsDir(slug))
    return this.getIdea(slug)
  }

  async renameIdea(slug: string, name: string): Promise<void> {
    const clean = name.trim()
    if (!clean) return
    await this.patchMeta(slug, (m) => ({ ...m, name: clean }))
  }

  /** Nada se apaga de vez: vai para `.lixeira/` dentro do vault. */
  async trashIdea(slug: string): Promise<void> {
    await this.fs.rename(ideaDir(slug), joinPath(TRASH_DIR, `${stamp()}-${slug}`))
  }

  // -------------------------------------------------------------- briefing

  async listTopics(slug: string): Promise<Topic[]> {
    const [meta, entries] = await Promise.all([this.readMeta(slug), this.fs.list(briefingDir(slug))])
    const files = new Map<string, Entry>()
    for (const e of entries) {
      if (!e.dir && extname(e.name) === 'md') files.set(basename(e.name, '.md'), e)
    }
    const ordered = meta.topics.filter((t) => files.has(t))
    const rest = [...files.keys()].filter((t) => !ordered.includes(t)).sort((a, b) => a.localeCompare(b))
    return [...ordered, ...rest].map((title) => ({
      title,
      path: topicPath(slug, title),
      mtime: files.get(title)!.mtime,
    }))
  }

  readTopic(slug: string, title: string): Promise<string> {
    return this.fs.readText(topicPath(slug, title))
  }

  async writeTopic(slug: string, title: string, content: string): Promise<Topic> {
    const clean = safeFileName(title)
    const path = topicPath(slug, clean)
    const existed = await this.fs.exists(path)
    await this.fs.writeText(path, content)
    await this.patchMeta(slug, (m) => ({
      ...m,
      topics: existed || m.topics.includes(clean) ? m.topics : [...m.topics, clean],
    }))
    return { title: clean, path, mtime: Date.now() }
  }

  async createTopic(slug: string, title = 'Sem título'): Promise<Topic> {
    const taken = new Set((await this.listTopics(slug)).map((t) => t.title))
    const unique = uniqueName(safeFileName(title), taken)
    return this.writeTopic(slug, unique, '')
  }

  async renameTopic(slug: string, from: string, to: string): Promise<string> {
    const clean = safeFileName(to)
    if (clean === from) return from
    const taken = new Set((await this.listTopics(slug)).map((t) => t.title).filter((t) => t !== from))
    const unique = uniqueName(clean, taken)
    await this.fs.rename(topicPath(slug, from), topicPath(slug, unique))
    await this.patchMeta(slug, (m) => {
      const topics = m.topics.includes(from) ? m.topics.map((t) => (t === from ? unique : t)) : [...m.topics, unique]
      return { ...m, topics }
    })
    return unique
  }

  async reorderTopics(slug: string, titles: string[]): Promise<void> {
    await this.patchMeta(slug, (m) => ({ ...m, topics: titles }))
  }

  async trashTopic(slug: string, title: string): Promise<void> {
    await this.fs.rename(topicPath(slug, title), joinPath(TRASH_DIR, `${stamp()}-${slug}`, `${title}.md`))
    await this.patchMeta(slug, (m) => ({ ...m, topics: m.topics.filter((t) => t !== title) }))
  }

  /** Salva a imagem e devolve o caminho relativo ao `.md`, que e o que vai no markdown. */
  saveBriefingAsset(slug: string, fileName: string, data: Uint8Array): Promise<string> {
    return this.saveAsset(briefingAssetsDir(slug), fileName, data)
  }

  /** Em `assets/` da versao, para imagens coladas nas notas. */
  saveBlendAsset(slug: string, version: number, fileName: string, data: Uint8Array): Promise<string> {
    return this.saveAsset(blendAssetsDir(slug, version), fileName, data)
  }

  /** Grava em `dir` com nome sem colisao e devolve `assets/<nome>`. */
  private async saveAsset(dir: string, fileName: string, data: Uint8Array): Promise<string> {
    return `assets/${await this.writeUnique(dir, fileName, data)}`
  }

  /** Grava em `dir` com nome sem colisao e devolve o nome. */
  private async writeUnique(dir: string, fileName: string, data: Uint8Array): Promise<string> {
    const ext = extname(fileName) || 'png'
    const base = slugify(basename(fileName, `.${ext}`)).slice(0, 40) || 'imagem'
    const taken = new Set((await this.fs.list(dir)).map((e) => e.name))
    let name = `${base}.${ext}`
    for (let i = 2; taken.has(name); i++) name = `${base}-${i}.${ext}`
    await this.fs.writeBytes(joinPath(dir, name), data)
    return name
  }

  async briefingImages(slug: string): Promise<string[]> {
    const entries = await this.fs.list(briefingAssetsDir(slug))
    return entries
      .filter((e) => !e.dir && IMAGE_EXTS.includes(extname(e.name)))
      .map((e) => joinPath(briefingAssetsDir(slug), e.name))
      .sort()
  }

  async briefingMarkdown(slug: string): Promise<string> {
    const topics = await this.listTopics(slug)
    const parts = await Promise.all(
      topics.map(async (t) => `## ${t.title}\n\n${(await this.readTopic(slug, t.title)).trim()}\n`),
    )
    return parts.join('\n')
  }

  // ----------------------------------------------------------- referencias

  /**
   * Pastas do quadro, uma por contexto, em ordem alfabetica. Um nivel so: a
   * pasta e `referencias/<nome>/`, com as imagens e o `referencias.json` dela.
   */
  async listReferenceFolders(slug: string): Promise<ReferenceFolder[]> {
    const dirs = (await this.fs.list(referencesDir(slug))).filter((e) => e.dir && !e.name.startsWith('.'))
    const folders = await Promise.all(
      dirs.map(async (d) => {
        const refs = await this.listReferencesIn(slug, d.name)
        return { name: d.name, path: referencesDir(slug, d.name), count: refs.length, covers: refs.slice(0, 3) }
      }),
    )
    return folders.sort((a, b) => a.name.localeCompare(b.name, 'pt-BR'))
  }

  /**
   * Imagens de uma pasta (`''` e a raiz, as fora de pasta), da mais nova para a
   * mais antiga, com nota e link. Sem `folder`, todas: a raiz e cada pasta.
   */
  async listReferences(slug: string, folder?: string): Promise<Reference[]> {
    if (folder !== undefined) return this.listReferencesIn(slug, folder)
    const folders = await this.listReferenceFolders(slug)
    const all = await Promise.all(['', ...folders.map((f) => f.name)].map((f) => this.listReferencesIn(slug, f)))
    return all.flat()
  }

  private async listReferencesIn(slug: string, folder: string): Promise<Reference[]> {
    const dir = this.referenceDir(slug, folder)
    const [entries, meta] = await Promise.all([this.fs.list(dir), this.readReferencesMeta(slug, folder)])
    return entries
      .filter((e) => !e.dir && IMAGE_EXTS.includes(extname(e.name)))
      .map((e) => ({
        id: joinPath(folder, e.name),
        file: e.name,
        folder,
        path: joinPath(dir, e.name),
        note: meta[e.name]?.note ?? '',
        link: meta[e.name]?.link,
        size: e.size,
        mtime: e.mtime,
      }))
      .sort((a, b) => b.mtime - a.mtime || a.file.localeCompare(b.file))
  }

  async createReferenceFolder(slug: string, name = 'Nova pasta'): Promise<string> {
    const taken = new Set((await this.fs.list(referencesDir(slug))).map((e) => e.name))
    const unique = uniqueName(safeFileName(name), taken)
    await this.fs.mkdir(referencesDir(slug, unique))
    await this.patchMeta(slug, (m) => m)
    return unique
  }

  async renameReferenceFolder(slug: string, from: string, to: string): Promise<string> {
    const clean = safeFileName(to)
    if (clean === from) return from
    const taken = new Set((await this.fs.list(referencesDir(slug))).map((e) => e.name).filter((n) => n !== from))
    const unique = uniqueName(clean, taken)
    await this.fs.rename(this.referenceDir(slug, from), referencesDir(slug, unique))
    await this.patchMeta(slug, (m) => m)
    return unique
  }

  /** A pasta inteira vai para a lixeira do vault, com as imagens e as notas. */
  async trashReferenceFolder(slug: string, name: string): Promise<void> {
    await this.fs.rename(this.referenceDir(slug, name), joinPath(TRASH_DIR, `${stamp()}-${slug}`, 'referencias', name))
    await this.patchMeta(slug, (m) => m)
  }

  /**
   * Pasta pelo nome que alguem escreveu ("checkout" acha "Checkout"); a que nao
   * existe e criada. Vazio e a raiz.
   */
  async resolveReferenceFolder(slug: string, name: string | undefined, create = true): Promise<string> {
    const wanted = name?.trim()
    if (!wanted) return ''
    const folders = (await this.fs.list(referencesDir(slug))).filter((e) => e.dir).map((e) => e.name)
    const found = folders.find((f) => f === wanted) ?? folders.find((f) => normalize(f) === normalize(wanted))
    if (found) return found
    if (!create) {
      throw new Error(`pasta de referencias nao encontrada: ${wanted} (${folders.length ? `ha: ${folders.join(', ')}` : 'o quadro nao tem pastas'})`)
    }
    return this.createReferenceFolder(slug, wanted)
  }

  async addReferences(slug: string, images: Upload[], folder = ''): Promise<void> {
    if (!images.length) return
    for (const image of images) await this.storeReference(slug, image, folder)
    await this.patchMeta(slug, (m) => m)
  }

  /**
   * Imagem igual byte a byte a uma da mesma pasta nao entra de novo (`existed`):
   * so ganha a nota e o link que ainda nao tinha. `folder` e criada se faltar.
   */
  async addReference(slug: string, image: Upload, options: AddReferenceOptions = {}): Promise<Reference & { existed: boolean }> {
    const folder = await this.resolveReferenceFolder(slug, options.folder)
    const { file, existed } = await this.storeReference(slug, image, folder)
    const current = (await this.readReferencesMeta(slug, folder))[file] ?? {}
    const note = current.note ?? (options.note?.trim() || undefined)
    const link = current.link ?? (options.link?.trim() || undefined)
    if (note !== current.note || link !== current.link) {
      await this.patchReferencesMeta(slug, folder, (all) => ({ ...all, [file]: { note, link } }))
    } else {
      await this.patchMeta(slug, (m) => m)
    }
    const path = joinPath(referencesDir(slug, folder), file)
    return { id: joinPath(folder, file), file, folder, path, note: note ?? '', link, size: image.data.length, mtime: Date.now(), existed }
  }

  /** `url` de uma imagem ou de uma pagina (vem a imagem de previa dela). */
  async addReferenceFromUrl(
    slug: string,
    url: string,
    get: HttpGet,
    options: AddReferenceOptions = {},
  ): Promise<Reference & { existed: boolean }> {
    const { image, link } = await fetchReference(url, get, options.link)
    return this.addReference(slug, image, { ...options, link })
  }

  /** `id`: `foto.jpg` ou `Pasta/foto.jpg`. */
  async setReferenceNote(slug: string, id: string, note: string): Promise<void> {
    const { folder, file } = splitReference(id)
    const all = await this.readReferencesMeta(slug, folder)
    const clean = note.trim() || undefined
    if (all[file]?.note === clean) return
    await this.patchReferencesMeta(slug, folder, (current) => ({ ...current, [file]: { ...current[file], note: clean } }))
  }

  async trashReference(slug: string, id: string): Promise<void> {
    const { folder, file } = splitReference(id)
    await this.fs.rename(
      joinPath(this.referenceDir(slug, folder), file),
      joinPath(TRASH_DIR, `${stamp()}-${slug}`, 'referencias', folder, file),
    )
    if (file in (await this.readReferencesMeta(slug, folder))) {
      await this.patchReferencesMeta(slug, folder, ({ [file]: _, ...rest }) => rest)
    } else {
      await this.patchMeta(slug, (m) => m)
    }
  }

  /** Leva a imagem, com nota e link, para outra pasta (`''`: fora de pasta). Devolve como ficou. */
  async moveReference(slug: string, id: string, to: string): Promise<Reference> {
    const { folder, file } = splitReference(id)
    const target = await this.resolveReferenceFolder(slug, to)
    const from = joinPath(this.referenceDir(slug, folder), file)
    if (target === folder) return (await this.listReferencesIn(slug, folder)).find((r) => r.file === file)!
    const dir = referencesDir(slug, target)
    const taken = new Set((await this.fs.list(dir)).map((e) => e.name))
    const ext = extname(file)
    const base = basename(file, `.${ext}`)
    let name = file
    for (let i = 2; taken.has(name); i++) name = `${base}-${i}.${ext}`
    await this.fs.rename(from, joinPath(dir, name))
    const meta = (await this.readReferencesMeta(slug, folder))[file]
    if (meta) {
      await this.patchReferencesMeta(slug, folder, ({ [file]: _, ...rest }) => rest)
      await this.patchReferencesMeta(slug, target, (all) => ({ ...all, [name]: meta }))
    } else {
      await this.patchMeta(slug, (m) => m)
    }
    return (await this.listReferencesIn(slug, target)).find((r) => r.file === name)!
  }

  /** Pasta do quadro ja existente; recusa nome que saia de `referencias/`. */
  private referenceDir(slug: string, folder: string): string {
    if (!folder) return referencesDir(slug)
    if (folder.includes('/') || folder.includes('\\')) throw new Error(`pasta de referencias invalida: ${folder}`)
    return safeJoin(referencesDir(slug), folder)
  }

  private async storeReference(slug: string, image: Upload, folder = ''): Promise<{ file: string; existed: boolean }> {
    const dir = this.referenceDir(slug, folder)
    const sameSize = (await this.fs.list(dir)).filter((e) => !e.dir && e.size === image.data.length)
    for (const e of sameSize) {
      const bytes = await this.fs.readBytes(joinPath(dir, e.name))
      if (bytes.every((b, i) => b === image.data[i])) return { file: e.name, existed: true }
    }
    return { file: await this.writeUnique(dir, image.name, image.data), existed: false }
  }

  private async readReferencesMeta(slug: string, folder = ''): Promise<ReferencesMeta> {
    const path = referencesMetaPath(slug, folder)
    if (!(await this.fs.exists(path))) return {}
    try {
      const parsed = ReferencesMetaSchema.safeParse(JSON.parse(await this.fs.readText(path)))
      return parsed.success ? parsed.data : {}
    } catch {
      // Escrita pela metade de outro lado (ADR-001): sem notas desta vez.
      return {}
    }
  }

  /** Entradas sem nota nem link saem do arquivo; sem nenhuma, o arquivo sai. */
  private async patchReferencesMeta(
    slug: string,
    folder: string,
    patch: (all: ReferencesMeta) => ReferencesMeta,
  ): Promise<void> {
    const all = patch(await this.readReferencesMeta(slug, folder))
    const clean = Object.fromEntries(Object.entries(all).filter(([, m]) => m.note || m.link))
    const path = referencesMetaPath(slug, folder)
    if (Object.keys(clean).length) await this.fs.writeText(path, JSON.stringify(clean, null, 2) + '\n')
    else if (await this.fs.exists(path)) await this.fs.remove(path)
    await this.patchMeta(slug, (m) => m)
  }

  // ---------------------------------------------------------------- blends

  async listBlends(slug: string): Promise<BlendVersion[]> {
    const entries = await this.fs.list(blendsDir(slug))
    const versions = entries
      .filter((e) => e.dir)
      .map((e) => parseVersionDir(e.name))
      .filter((v): v is number => v !== null)
    const blends = await Promise.all(versions.map((v) => this.getBlend(slug, v)))
    return blends.sort((a, b) => b.version - a.version)
  }

  async getBlend(slug: string, version: number): Promise<BlendVersion> {
    const dir = blendDir(slug, version)
    const entries = await this.fs.list(dir)
    if (!entries.length && !(await this.fs.exists(dir))) throw new Error(`versao v${version} nao existe`)
    const meta = await this.readBlendMeta(slug, version, entries)
    const created = Date.parse(meta.createdAt)
    const styled = Math.max(0, ...entries.filter((e) => SHARED.includes(e.name)).map((e) => e.mtime))
    const html = entries.filter((e) => !e.dir && extname(e.name) === 'html')
    const screens: Screen[] = await Promise.all(
      html.map(async (e) => {
        const path = joinPath(dir, e.name)
        const own = meta.screens?.[e.name]
        const title = await this.screenTitle(path, e)
        return {
          file: e.name,
          path,
          title,
          ...screenName(title, own?.group),
          ...(own?.status ? { status: own.status } : {}),
          fresh: meta.basedOn !== undefined && e.mtime > created,
          updatedAt: Math.max(e.mtime, styled),
        }
      }),
    )
    screens.sort((a, b) =>
      a.file === 'index.html' ? -1 : b.file === 'index.html' ? 1 : a.file.localeCompare(b.file),
    )
    const notes = entries.find((e) => e.name === 'notas.md')
    const title = notes && notesTitle(await this.read(notesPath(slug, version), notes))
    return {
      version,
      ...(title ? { title } : {}),
      path: dir,
      createdAt: meta.createdAt,
      basedOn: meta.basedOn,
      screens,
      updatedAt: Math.max(0, ...entries.map((e) => e.mtime)),
    }
  }

  private async readBlendMeta(slug: string, version: number, entries: Entry[]): Promise<BlendMeta> {
    const path = blendMetaPath(slug, version)
    const entry = entries.find((e) => e.name === 'blend.json')
    if (entry) {
      const text = await this.read(path, entry)
      const parsed = BlendMetaSchema.safeParse(parseJson(text))
      if (parsed.success) return parsed.data
    }
    const oldest = Math.min(Date.now(), ...entries.map((e) => e.mtime))
    return { createdAt: new Date(oldest).toISOString() }
  }

  private async writeBlendMeta(slug: string, version: number, meta: BlendMeta): Promise<void> {
    await this.fs.writeText(blendMetaPath(slug, version), JSON.stringify(meta, null, 2) + '\n')
  }

  async organizeScreens(slug: string, version: number, changes: ScreenChange[]): Promise<BlendVersion> {
    const blend = await this.getBlend(slug, version)
    const missing = changes.find((c) => !blend.screens.some((s) => s.file === c.file))
    if (missing) throw new Error(`v${version} nao tem ${missing.file}`)
    const meta = await this.readBlendMeta(slug, version, await this.fs.list(blendDir(slug, version)))
    const screens = { ...meta.screens }
    for (const c of changes) {
      const next = { ...screens[c.file] }
      if (c.group !== undefined) next.group = c.group?.trim() || undefined
      if (c.status !== undefined) next.status = c.status ?? undefined
      const clean = Object.fromEntries(Object.entries(next).filter(([, v]) => v !== undefined))
      if (Object.keys(clean).length) screens[c.file] = clean
      else delete screens[c.file]
    }
    const { screens: _, ...rest } = meta
    await this.writeBlendMeta(slug, version, Object.keys(screens).length ? { ...rest, screens } : rest)
    return this.getBlend(slug, version)
  }

  private async screenTitle(path: string, entry: Entry): Promise<string> {
    const file = basename(path)
    try {
      const head = (await this.read(path, entry)).slice(0, 4000)
      const m = /<title[^>]*>([^<]*)<\/title>/i.exec(head)
      const title = m?.[1]?.trim()
      if (title) return decodeEntities(title)
    } catch {
      /* cai no nome do arquivo */
    }
    return basename(file, '.html')
  }

  /**
   * Nova versao. Sem `from`, copia a mais nova; com `from: 'empty'` (ou sem
   * nenhuma versao ainda), comeca do modelo.
   */
  async createBlend(slug: string, opts: { from?: number | 'empty'; notes?: string; kit?: boolean } = {}): Promise<BlendVersion> {
    const existing = await this.listBlends(slug)
    const next = (existing[0]?.version ?? 0) + 1
    const from = opts.from === 'empty' ? undefined : (opts.from ?? existing[0]?.version)
    const dir = blendDir(slug, next)

    let carried: BlendMeta['screens']
    if (from !== undefined) {
      if (!existing.some((b) => b.version === from)) throw new Error(`versao v${from} nao existe`)
      await this.fs.copy(blendDir(slug, from), dir)
      await this.fs.remove(commentsPath(slug, next))
      const source = await this.readBlendMeta(slug, from, await this.fs.list(blendDir(slug, from)))
      const screens = Object.entries(source.screens ?? {})
      for (const [file, m] of screens) {
        if (m.status === 'discarded') await this.fs.remove(safeJoin(dir, file))
      }
      carried = Object.fromEntries(screens.filter(([, m]) => m.status !== 'discarded'))
    } else {
      const meta = await this.readMeta(slug)
      const piece = meta.kind === 'piece'
      const kit = piece || opts.kit !== false
      await this.writeTokens(slug, next, STARTER_TOKENS)
      const starters = Object.entries(piece ? STARTER_PIECE_COMPONENTS : STARTER_COMPONENTS)
      for (const [file, html] of starters.filter(([file]) => kit || file === 'base.html')) {
        await this.fs.writeText(joinPath(componentsDir(slug, next), file), html)
      }
      await this.buildComponents(slug, next)
      if (piece) {
        await this.fs.writeText(joinPath(blendAssetsDir(slug, next), 'peca.svg'), starterPieceSvg(meta.name))
        await this.fs.writeText(joinPath(dir, 'index.html'), starterPiece(meta.name))
      } else {
        await this.fs.writeText(joinPath(dir, 'index.html'), kit ? starterScreen(meta.name) : blankScreen(meta.name))
      }
    }
    await this.writeBlendMeta(slug, next, {
      createdAt: now(),
      ...(from !== undefined ? { basedOn: from } : {}),
      ...(carried && Object.keys(carried).length ? { screens: carried } : {}),
    })
    await this.fs.writeText(notesPath(slug, next), opts.notes ?? '')
    await this.patchMeta(slug, (m) => m)
    return this.getBlend(slug, next)
  }

  async trashBlend(slug: string, version: number): Promise<void> {
    await this.fs.rename(blendDir(slug, version), joinPath(TRASH_DIR, `${stamp()}-${slug}-v${version}`))
  }

  /** Regenera o `tokens.css` se ele nao bate com o `tokens.json` (editado direto no disco). */
  async buildTokensCss(slug: string, version: number): Promise<void> {
    const css = tokensToCss(await this.readTokens(slug, version), await this.listIcons(slug, version))
    const path = tokensCssPath(slug, version)
    if (!(await this.fs.exists(path)) || (await this.fs.readText(path)) !== css) await this.fs.writeText(path, css)
  }

  async readTokens(slug: string, version: number): Promise<Tokens> {
    const path = tokensPath(slug, version)
    if (!(await this.fs.exists(path))) return EMPTY_TOKENS
    const parsed = TokensSchema.safeParse(JSON.parse(await this.fs.readText(path)))
    if (!parsed.success) throw new Error(`tokens.json invalido: ${parsed.error.issues[0]?.message ?? ''}`)
    return parsed.data
  }

  async writeTokens(slug: string, version: number, tokens: Tokens): Promise<Tokens> {
    const clean = TokensSchema.parse(tokens)
    await this.fs.writeText(tokensPath(slug, version), JSON.stringify(clean, null, 2) + '\n')
    await this.fs.writeText(tokensCssPath(slug, version), tokensToCss(clean, await this.listIcons(slug, version)))
    return clean
  }

  readBlendFile(slug: string, version: number, file: string): Promise<string> {
    return this.fs.readText(safeJoin(blendDir(slug, version), file))
  }

  /**
   * `tokens.json` passa pela validacao e regenera o `tokens.css`; um
   * `componentes/*.html` regenera o `componentes.css`. Os dois gerados nao se
   * escrevem a mao.
   */
  async writeBlendFile(slug: string, version: number, file: string, content: string): Promise<string> {
    const path = safeJoin(blendDir(slug, version), file)
    if (!(await this.fs.exists(blendDir(slug, version)))) throw new Error(`versao v${version} nao existe`)
    if (path === tokensCssPath(slug, version)) throw new Error('tokens.css e gerado: escreva o tokens.json')
    if (path === componentsCssPath(slug, version)) throw new Error('componentes.css e gerado: escreva componentes/*.html')
    if (path === partsJsPath(slug, version)) throw new Error('partes.js e gerado: escreva partes/*.html')
    if (path === tokensPath(slug, version)) {
      await this.writeTokens(slug, version, TokensSchema.parse(JSON.parse(content)))
    } else {
      await this.fs.writeText(path, content)
      if (isComponentFile(slug, version, path)) await this.buildComponents(slug, version)
      if (isInside(partsDir(slug, version), path, 'html')) await this.buildParts(slug, version)
      if (isInside(iconsDir(slug, version), path, 'svg')) await this.buildTokensCss(slug, version)
    }
    return path
  }

  // ----------------------------------------------------------- comentarios

  async listComments(slug: string, version: number): Promise<Comment[]> {
    const path = commentsPath(slug, version)
    if (!(await this.fs.exists(path))) return []
    try {
      const parsed = CommentsSchema.safeParse(JSON.parse(await this.fs.readText(path)))
      return parsed.success ? parsed.data : []
    } catch {
      // Escrita pela metade de outro lado (ADR-001).
      return []
    }
  }

  async addComment(slug: string, version: number, comment: Omit<Comment, 'id' | 'createdAt'>): Promise<Comment> {
    const created: Comment = { ...comment, id: `c${Date.now().toString(36)}`, createdAt: now() }
    await this.patchComments(slug, version, (all) => [...all, created])
    return created
  }

  /** `answer` e o que o agente fez; sem `resolved`, reabre. */
  async resolveComment(slug: string, version: number, id: string, resolved: boolean, answer?: string): Promise<Comment> {
    let found: Comment | undefined
    await this.patchComments(slug, version, (all) =>
      all.map((c) => {
        if (c.id !== id) return c
        found = resolved
          ? { ...c, resolvedAt: now(), ...(answer?.trim() ? { answer: answer.trim() } : {}) }
          : { ...c, resolvedAt: undefined, answer: undefined }
        return found
      }),
    )
    if (!found) throw new Error(`comentario ${id} nao existe na v${version}`)
    return found
  }

  async deleteComment(slug: string, version: number, id: string): Promise<void> {
    await this.patchComments(slug, version, (all) => all.filter((c) => c.id !== id))
  }

  private async patchComments(slug: string, version: number, patch: (all: Comment[]) => Comment[]): Promise<void> {
    if (!(await this.fs.exists(blendDir(slug, version)))) throw new Error(`versao v${version} nao existe`)
    const all = patch(await this.listComments(slug, version))
    await this.fs.writeText(commentsPath(slug, version), JSON.stringify(all, null, 2) + '\n')
    await this.patchMeta(slug, (m) => m)
  }

  // ----------------------------------------------------------- componentes

  async listComponents(slug: string, version: number): Promise<ComponentInfo[]> {
    const files = await this.files(componentsDir(slug, version), 'html')
    return files.map((f) => parseComponent(f.name, f.path, f.text)).sort(componentOrder)
  }

  /**
   * Regenera o `componentes.css` se ele mudou. Quem edita `componentes/` direto
   * no disco depende disto: o app chama ao ver a pasta mudar, o MCP no
   * `verificar_blend`.
   */
  async buildComponents(slug: string, version: number): Promise<ComponentInfo[]> {
    const components = await this.listComponents(slug, version)
    const path = componentsCssPath(slug, version)
    const exists = await this.fs.exists(path)
    if (!components.length && !exists) return components
    const css = componentsToCss(components)
    if (!exists || (await this.fs.readText(path)) !== css) await this.fs.writeText(path, css)
    return components
  }

  async listParts(slug: string, version: number): Promise<PartInfo[]> {
    const files = await this.files(partsDir(slug, version), 'html')
    return files.map((f) => parsePart(f.name, f.path, f.text)).sort((a, b) => a.file.localeCompare(b.file))
  }

  async buildParts(slug: string, version: number): Promise<PartInfo[]> {
    const parts = await this.listParts(slug, version)
    const path = partsJsPath(slug, version)
    const exists = await this.fs.exists(path)
    if (!parts.length && !exists) return parts
    const js = partsToJs(parts)
    if (!exists || (await this.fs.readText(path)) !== js) await this.fs.writeText(path, js)
    return parts
  }

  async listIcons(slug: string, version: number): Promise<Icon[]> {
    const files = await this.files(iconsDir(slug, version), 'svg')
    return files
      .map((f) => ({ name: iconName(f.name), file: f.name, path: f.path, svg: f.text }))
      .sort((a, b) => a.name.localeCompare(b.name))
  }

  async addIcon(slug: string, version: number, name: string, svg: string): Promise<Icon> {
    if (!(await this.fs.exists(blendDir(slug, version)))) throw new Error(`versao v${version} nao existe`)
    const file = `${slugify(name) || 'icone'}.svg`
    const path = joinPath(iconsDir(slug, version), file)
    await this.fs.writeText(path, svg)
    await this.buildTokensCss(slug, version)
    return { name: iconName(file), file, path, svg }
  }

  async checkBlend(slug: string, version: number): Promise<CoherenceIssue[]> {
    const [blend, components, parts, screens, icons] = await Promise.all([
      this.getBlend(slug, version),
      this.files(componentsDir(slug, version), 'html'),
      this.files(partsDir(slug, version), 'html'),
      this.files(blendDir(slug, version), 'html'),
      this.listIcons(slug, version),
    ])
    if (!components.length) return []
    const known = new Set(components.flatMap((c) => parseComponent(c.name, c.path, c.text).classes))
    const names = new Set(parts.map((p) => parsePart(p.name, p.path, p.text).name))
    const vars = new Set(icons.map((i) => iconVar(i.name)))
    const discarded = new Set(blend.screens.filter((s) => s.status === 'discarded').map((s) => s.file))
    return [
      ...components.flatMap((c) => {
        const file = `componentes/${c.name}`
        return [...checkComponent(file, c.text), ...checkIcons(file, c.text, vars)]
      }),
      ...parts.flatMap((p) => {
        const file = `partes/${p.name}`
        return [...checkPart(file, p.text, known), ...checkPartUse(file, p.text, names, '../partes.js'), ...checkIcons(file, p.text, vars)]
      }),
      ...screens
        .filter((s) => !discarded.has(s.name))
        .flatMap((s) => [
          ...checkScreen(s.name, s.text, known),
          ...checkPartUse(s.name, s.text, names, 'partes.js'),
          ...checkIcons(s.name, s.text, vars),
        ]),
    ].sort((a, b) => a.file.localeCompare(b.file) || a.line - b.line)
  }

  async listBlendFiles(slug: string, version: number): Promise<RecursiveFile[]> {
    return this.walk(blendDir(slug, version))
  }

  async listBlendAssets(slug: string, version: number): Promise<Asset[]> {
    const files = await this.walk(blendDir(slug, version))
    return files
      .map((f) => ({ file: f.file, path: f.path, ext: extname(f.file), size: f.size }))
      .filter((f) => IMAGE_EXTS.includes(f.ext) || FONT_EXTS.includes(f.ext))
  }

  async readNotes(slug: string, version: number): Promise<string> {
    const path = notesPath(slug, version)
    return (await this.fs.exists(path)) ? this.fs.readText(path) : ''
  }

  writeNotes(slug: string, version: number, content: string): Promise<void> {
    return this.fs.writeText(notesPath(slug, version), content)
  }

  private async walk(dir: string, prefix = ''): Promise<RecursiveFile[]> {
    const entries = await this.fs.list(prefix ? joinPath(dir, prefix) : dir)
    const nested = await Promise.all(
      entries.map(async (e): Promise<RecursiveFile[]> => {
        const rel = prefix ? `${prefix}/${e.name}` : e.name
        if (e.dir) return this.walk(dir, rel)
        return [{ file: rel, path: joinPath(dir, rel), size: e.size, mtime: e.mtime }]
      }),
    )
    return nested.flat().sort((a, b) => a.file.localeCompare(b.file))
  }

  // ----------------------------------------------------------------- busca

  async search(query: string): Promise<IdeaMatch[]> {
    const q = normalize(query)
    if (!q) return []
    const words = q.split(/\s+/)
    const ideas = await this.listIdeas()
    const matches = await Promise.all(
      ideas.map(async (idea): Promise<IdeaMatch | null> => {
        const name = normalize(idea.name)
        const base = { slug: idea.slug, name: idea.name }
        if (name === q || idea.slug === q) return { ...base, score: 100 }
        if (name.startsWith(q)) return { ...base, score: 85 }
        if (name.includes(q) || idea.slug.includes(slugify(q))) return { ...base, score: 70 }
        if (words.every((w) => name.includes(w))) return { ...base, score: 60 }
        const topics = await this.listTopics(idea.slug)
        const topic = topics.find((t) => normalize(t.title).includes(q))
        if (topic) return { ...base, score: 40, hit: `topico "${topic.title}"` }
        for (const t of topics) {
          const text = await this.readTopic(idea.slug, t.title)
          const at = normalize(text).indexOf(q)
          if (at >= 0) {
            const snippet = text.slice(Math.max(0, at - 40), at + q.length + 40).replace(/\s+/g, ' ')
            return { ...base, score: 25, hit: `"…${snippet}…" em ${t.title}` }
          }
        }
        return null
      }),
    )
    return matches.filter((m): m is IdeaMatch => m !== null).sort((a, b) => b.score - a.score)
  }

  /** Aceita slug, nome exato ou um pedaco do nome, desde que nao seja ambiguo. */
  async resolveIdea(ref: string): Promise<string> {
    if (await this.fs.exists(ideaDir(ref.trim()))) return ref.trim()
    const matches = await this.search(ref)
    const [top, second] = matches
    if (top && top.score >= 60 && (!second || top.score > second.score)) return top.slug
    if (!matches.length) throw new Error(`nenhuma ideia encontrada para "${ref}"`)
    const list = matches.slice(0, 5).map((m) => `${m.name} (${m.slug})`).join(', ')
    throw new Error(`"${ref}" e ambiguo. Candidatas: ${list}`)
  }
}

function isComponentFile(slug: string, version: number, path: string): boolean {
  return isInside(componentsDir(slug, version), path, 'html')
}

function isInside(dir: string, path: string, ext: string): boolean {
  return path.startsWith(dir + '/') && extname(path) === ext
}
