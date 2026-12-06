import { basename, extname } from './fs.ts'
import { IMAGE_EXTS } from './paths.ts'
import type { Upload } from './vault.ts'

/** Resposta de um GET; `url` e a final, depois dos redirecionamentos. */
export interface HttpResponse {
  url: string
  type: string
  data: Uint8Array
}

/** GET para fora do vault: `fetch` no Node, comando do Tauri no app (a webview esbarra no CORS). */
export type HttpGet = (url: string) => Promise<HttpResponse>

export const USER_AGENT = 'mocha/0.1 (+https://github.com/valb-mig/mocha.app)'
export const MAX_DOWNLOAD = 30 * 1024 * 1024

// Os erros daqui aparecem na interface e na extensao, por isso com acento.

const TYPE_EXT: Record<string, string> = {
  'image/jpeg': 'jpg',
  'image/png': 'png',
  'image/webp': 'webp',
  'image/gif': 'gif',
  'image/svg+xml': 'svg',
  'image/avif': 'avif',
}

/** Na ordem em que valem: a primeira que a pagina tiver e a imagem de previa. */
const PREVIEW_KEYS = ['og:image:secure_url', 'og:image', 'og:image:url', 'twitter:image', 'twitter:image:src', 'image_src']

export function decodeEntities(text: string): string {
  return text
    .replace(/&#x([0-9a-f]+);/gi, (_, n) => String.fromCodePoint(parseInt(n, 16)))
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&')
}

function attributes(tag: string): Record<string, string> {
  const out: Record<string, string> = {}
  for (const m of tag.matchAll(/([\w:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))/g)) {
    out[m[1]!.toLowerCase()] = decodeEntities(m[2] ?? m[3] ?? m[4] ?? '')
  }
  return out
}

/** `og:image` e afins, resolvida contra `base`. Os atributos vem em qualquer ordem. */
export function previewImage(html: string, base: string): string | null {
  const found = new Map<string, string>()
  for (const [tag, element] of html.matchAll(/<(meta|link)\b[^>]*>/gi)) {
    const a = attributes(tag)
    const [key, value] =
      element!.toLowerCase() === 'link'
        ? [a.rel?.toLowerCase().split(/\s+/).includes('image_src') ? 'image_src' : '', a.href]
        : [(a.property ?? a.name ?? '').toLowerCase(), a.content]
    if (PREVIEW_KEYS.includes(key) && value && !found.has(key)) found.set(key, value)
  }
  for (const key of PREVIEW_KEYS) {
    const value = found.get(key)
    if (!value) continue
    try {
      return new URL(value, base).href
    } catch {
      /* proxima */
    }
  }
  return null
}

/** Miniatura do Pinterest (`i.pinimg.com/236x/...`) -> a mesma imagem em `originals/`. */
export function pinterestOriginal(url: string): string | null {
  const m = /^https:\/\/i\.pinimg\.com\/\d+x\d*(?:_RS)?\/(.+)$/.exec(url)
  return m ? `https://i.pinimg.com/originals/${m[1]}` : null
}

function imageExt(res: HttpResponse): string | null {
  const type = res.type.split(';')[0]!.trim().toLowerCase()
  if (TYPE_EXT[type]) return TYPE_EXT[type]
  // CDN que nao diz o tipo: confia na extensao da URL.
  const ext = extname(new URL(res.url).pathname)
  return (type === '' || type === 'application/octet-stream') && IMAGE_EXTS.includes(ext) ? ext : null
}

function toUpload(res: HttpResponse, ext: string): Upload {
  if (res.data.length > MAX_DOWNLOAD) throw new Error('imagem maior que 30 MB')
  let name = 'imagem'
  try {
    name = basename(decodeURIComponent(new URL(res.url).pathname)) || name
  } catch {
    /* nome padrao */
  }
  const dot = name.lastIndexOf('.')
  return { name: `${dot > 0 ? name.slice(0, dot) : name}.${ext}`, data: res.data }
}

function fromDataUrl(url: string): Upload {
  const m = /^data:([^;,]+)(;base64)?,(.*)$/s.exec(url)
  const ext = m && TYPE_EXT[m[1]!.toLowerCase()]
  if (!m || !ext) throw new Error('data: sem imagem reconhecida')
  const raw = m[2] ? atob(m[3]!) : decodeURIComponent(m[3]!)
  const data = Uint8Array.from(raw, (c) => c.charCodeAt(0))
  if (data.length > MAX_DOWNLOAD) throw new Error('imagem maior que 30 MB')
  return { name: `colada.${ext}`, data }
}

function checkHttp(url: string): string {
  let parsed: URL
  try {
    parsed = new URL(url.trim())
  } catch {
    throw new Error(`URL inválida: ${url}`)
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') throw new Error(`só links http e https: ${url}`)
  return parsed.href
}

/** Pin do Pinterest tenta a original antes. */
async function download(url: string, get: HttpGet): Promise<HttpResponse> {
  const original = pinterestOriginal(url)
  if (original) {
    const res = await get(original).catch(() => null)
    if (res && imageExt(res)) return res
  }
  return get(url)
}

export interface WebReference {
  image: Upload
  /** Pagina de onde veio. */
  link?: string
}

/**
 * A imagem de uma URL: a propria, se for imagem, ou a de previa da pagina
 * (`og:image`). Sem `link`, o link guardado e a pagina (ou a imagem, se a URL
 * ja era a imagem).
 */
export async function fetchReference(url: string, get: HttpGet, link?: string): Promise<WebReference> {
  if (url.startsWith('data:')) return { image: fromDataUrl(url), link }
  const res = await download(checkHttp(url), get)
  const ext = imageExt(res)
  if (ext) return { image: toUpload(res, ext), link: link ?? res.url }

  const type = res.type.split(';')[0]!.trim().toLowerCase()
  if (type !== 'text/html' && type !== 'application/xhtml+xml') {
    throw new Error(`não é imagem nem página (${type || 'tipo desconhecido'})`)
  }
  const src = previewImage(new TextDecoder().decode(res.data), res.url)
  if (!src) throw new Error('a página não tem imagem de prévia (og:image)')
  const image = await download(checkHttp(src), get)
  const imageType = imageExt(image)
  if (!imageType) throw new Error(`a imagem de prévia da página não é imagem (${image.type || 'tipo desconhecido'})`)
  return { image: toUpload(image, imageType), link: link ?? res.url }
}
