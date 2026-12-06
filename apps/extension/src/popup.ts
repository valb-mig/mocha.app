import { api, buildMenus, call } from './browser.ts'
import { collectImages, type PageInfo } from './page.ts'
import type { AddReply, IdeaItem, IdeasReply } from './protocol.ts'

const app = document.getElementById('app')!

function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Record<string, string> = {},
  ...children: (Node | string | false | null | undefined)[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag)
  for (const [key, value] of Object.entries(attrs)) el.setAttribute(key, value)
  el.append(...children.filter((c): c is Node | string => !!c))
  return el
}

const show = (...nodes: (Node | null)[]) => app.replaceChildren(...nodes.filter((n): n is Node => n !== null))

/** `?tab=<id>` abre o popup como pagina apontando para outra aba, para testar. */
async function readPage(): Promise<PageInfo | null> {
  const asked = Number(new URLSearchParams(location.search).get('tab'))
  const tabId = asked || (await api.tabs.query({ active: true, currentWindow: true }))[0]?.id
  if (!tabId) return null
  try {
    const [result] = await api.scripting.executeScript({ target: { tabId }, func: collectImages })
    return (result?.result as PageInfo | undefined) ?? null
  } catch {
    // Pagina do navegador ou loja de extensoes: a extensao nao entra.
    return null
  }
}

function failed(error: string, missing?: boolean) {
  show(
    h('p', {}, missing ? 'A extensão não achou o mocha neste computador.' : 'A ponte com o mocha falhou.'),
    missing
      ? h('p', { class: 'muted' }, 'No repositório do mocha, rode ', h('code', {}, 'deploy/install.sh'), ' e reinicie o navegador.')
      : null,
    h('p', { class: 'faint' }, error),
  )
}

function form(ideas: IdeaItem[], page: PageInfo | null, last?: string, lastFolders: Record<string, string> = {}) {
  const select = h('select', { 'aria-label': 'Ideia' })
  for (const idea of ideas) select.append(h('option', { value: idea.slug }, idea.name))
  if (last && ideas.some((i) => i.slug === last)) select.value = last

  // Pasta do quadro: aparece so quando a ideia tem pastas, na ultima usada nela.
  const folderLabel = h('div', { class: 'label' }, 'Pasta')
  const folder = h('select', { 'aria-label': 'Pasta' })
  const fillFolders = () => {
    const idea = ideas.find((i) => i.slug === select.value)
    const folders = idea?.folders ?? []
    folder.replaceChildren(h('option', { value: '' }, 'Fora de pasta'), ...folders.map((f) => h('option', { value: f }, f)))
    const remembered = idea && lastFolders[idea.slug]
    folder.value = remembered && folders.includes(remembered) ? remembered : ''
    folderLabel.hidden = folder.hidden = !folders.length
  }
  select.addEventListener('change', fillFolders)
  fillFolders()

  const images = page?.images ?? []
  const chosen = new Set(images.slice(0, 1).map((i) => i.src))
  const grid = h('div', { class: 'grid' })
  for (const image of images) {
    const thumb = h('button', { class: 'thumb', 'aria-pressed': String(chosen.has(image.src)), title: image.src })
    thumb.append(h('img', { src: image.src, alt: '', referrerpolicy: 'no-referrer' }))
    thumb.addEventListener('click', () => {
      if (chosen.has(image.src)) chosen.delete(image.src)
      else chosen.add(image.src)
      thumb.setAttribute('aria-pressed', String(chosen.has(image.src)))
      update()
    })
    grid.append(thumb)
  }

  const note = h('textarea', { placeholder: 'Nota (opcional): o que aproveitar daqui…', rows: '2' })
  const send = h('button', { class: 'primary' })
  const status = h('p', { class: 'status' })
  const update = () => {
    const n = chosen.size
    send.textContent = n === 1 ? 'Enviar 1 imagem' : `Enviar ${n} imagens`
    send.disabled = n === 0
  }
  update()

  send.addEventListener('click', async () => {
    const idea = ideas.find((i) => i.slug === select.value)!
    send.disabled = true
    status.className = 'status'
    const errors: string[] = []
    let existed = 0
    const urls = [...chosen]
    for (const [i, url] of urls.entries()) {
      status.textContent = `Enviando ${i + 1} de ${urls.length}…`
      const reply = await call<AddReply>({
        type: 'add',
        idea: idea.slug,
        folder: folder.value,
        url,
        link: page?.url,
        note: note.value,
      })
      if (!reply.ok) errors.push(reply.error)
      else if (reply.existed) existed++
    }
    await api.storage.local.set({ lastIdea: idea.slug, lastFolders: { ...lastFolders, [idea.slug]: folder.value } })
    void buildMenus()
    if (errors.length) {
      const count = errors.length === urls.length ? '' : ` ${errors.length} de ${urls.length}`
      status.className = 'status error'
      status.textContent = `Não deu para enviar${count}: ${errors[0]}`
      send.disabled = false
      return
    }
    const where = folder.value ? `${idea.name} › ${folder.value}` : idea.name
    status.textContent = existed === urls.length ? `Já estava em ${where}` : `Enviado para ${where}`
    setTimeout(() => window.close(), 1200)
  })

  show(
    h('div', { class: 'label' }, 'Ideia'),
    select,
    folderLabel,
    folder,
    images.length
      ? grid
      : h(
          'p',
          { class: 'muted' },
          page
            ? 'Nenhuma imagem grande nesta página.'
            : 'Esta página não deixa a extensão ler as imagens. Use o clique direito numa imagem.',
        ),
    images.length ? note : null,
    images.length ? send : null,
    status,
  )
}

async function main() {
  const [ideas, page, stored] = await Promise.all([
    call<IdeasReply>({ type: 'ideas' }),
    readPage(),
    api.storage.local.get(['lastIdea', 'lastFolders']) as Promise<{ lastIdea?: string; lastFolders?: Record<string, string> }>,
  ])
  void buildMenus()
  if (!ideas.ok) failed(ideas.error, ideas.missing)
  else if (!ideas.ideas.length) show(h('p', { class: 'muted' }, 'Nenhuma ideia no vault. Crie uma no mocha primeiro.'))
  else form(ideas.ideas, page, stored.lastIdea, stored.lastFolders)
}

void main()
