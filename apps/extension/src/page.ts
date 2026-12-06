/*
 * Funcoes que rodam dentro da aba, por `scripting.executeScript`. O navegador
 * serializa cada uma: nada de fora dela (import, constante do modulo) existe la.
 */

export interface Candidate {
  src: string
  width: number
  height: number
}

export interface PageInfo {
  url: string
  title: string
  images: Candidate[]
}

/** A imagem de previa da pagina e as imagens grandes, primeiro as que estao na tela. */
export function collectImages(): PageInfo {
  const seen = new Set<string>()
  const images: Candidate[] = []
  const push = (src: string | null | undefined, width = 0, height = 0) => {
    if (!src) return
    let href: string
    try {
      href = new URL(src, location.href).href
    } catch {
      return
    }
    // O mesmo pin aparece em varios tamanhos (236x, 736x...): conta uma vez.
    const key = href.replace(/^https:\/\/i\.pinimg\.com\/[^/]+\//, 'pinimg/')
    if (!/^(https?:|data:image\/)/.test(href) || seen.has(key)) return
    seen.add(key)
    images.push({ src: href, width, height })
  }

  for (const key of ['og:image:secure_url', 'og:image', 'twitter:image']) {
    push(document.querySelector<HTMLMetaElement>(`meta[property="${key}"], meta[name="${key}"]`)?.content)
  }
  const onScreen = (img: HTMLImageElement) => {
    const r = img.getBoundingClientRect()
    return r.width > 0 && r.bottom > 0 && r.top < innerHeight
  }
  const big = [...document.images].filter((img) => img.naturalWidth >= 150 && img.naturalHeight >= 150)
  const area = (img: HTMLImageElement) => img.naturalWidth * img.naturalHeight
  const ordered = [...big.filter(onScreen), ...big.filter((img) => !onScreen(img)).sort((a, b) => area(b) - area(a))]
  for (const img of ordered) push(img.currentSrc || img.src, img.naturalWidth, img.naturalHeight)

  return { url: location.href, title: document.title, images: images.slice(0, 40) }
}

/** Aviso no canto da pagina, no tema do mocha. Chamado de novo, troca o texto do mesmo aviso. */
export function showToast(text: string, state: 'busy' | 'ok' | 'error') {
  const id = 'mocha-extension-toast'
  let host = document.getElementById(id)
  if (!host) {
    host = document.createElement('div')
    host.id = id
    host.style.cssText = 'all:initial;position:fixed;z-index:2147483647;left:50%;bottom:24px;translate:-50% 0'
    const root = host.attachShadow({ mode: 'open' })
    const box = document.createElement('div')
    box.style.cssText =
      'display:flex;align-items:center;gap:10px;padding:10px 14px;border-radius:10px;background:#231d18;' +
      'border:1px solid #45382e;color:#efe5d6;font:13px/1.4 system-ui,sans-serif;box-shadow:0 12px 32px #0008'
    const dot = document.createElement('span')
    dot.style.cssText = 'width:8px;height:8px;border-radius:50%;flex:none'
    box.append(dot, document.createElement('span'))
    root.append(box)
    document.documentElement.append(host)
    box.animate([{ opacity: 0, translate: '0 6px' }, { opacity: 1, translate: '0 0' }], { duration: 180, easing: 'ease-out' })
  }
  const box = host.shadowRoot!.firstElementChild as HTMLElement
  const [dot, label] = box.children as unknown as [HTMLElement, HTMLElement]
  label.textContent = text
  dot.style.background = state === 'error' ? '#d4705a' : '#c98f5a'
  dot.style.opacity = state === 'busy' ? '0.5' : '1'

  const timer = Number(host.dataset.timer)
  if (timer) clearTimeout(timer)
  if (state === 'busy') return
  host.dataset.timer = String(
    setTimeout(() => {
      box.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 200 }).onfinish = () => host.remove()
    }, 2800),
  )
}
