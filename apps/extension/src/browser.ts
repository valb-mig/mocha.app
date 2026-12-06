import { HOST, type ErrorReply, type IdeasReply, type Request } from './protocol.ts'

/** `browser` no Firefox e no Zen; `chrome` nos outros. Os dois devolvem promessas no MV3. */
export const api: typeof chrome = (globalThis as { browser?: typeof chrome }).browser ?? chrome

/** Uma mensagem para o host; o navegador roda o host a cada chamada. */
export async function call<T>(request: Request): Promise<T | ErrorReply> {
  try {
    return (await api.runtime.sendNativeMessage(HOST, request)) as T | ErrorReply
  } catch (error) {
    // Chrome: "Specified native messaging host not found."; Firefox: "No such native application".
    const message = error instanceof Error ? error.message : String(error)
    return { ok: false, error: message, missing: /not found|no such native application|forbidden/i.test(message) }
  }
}

const MENU = 'mocha'
const CONTEXTS: chrome.contextMenus.CreateProperties['contexts'] = ['image', 'link', 'page']
const create = (props: chrome.contextMenus.CreateProperties) =>
  api.contextMenus.create({ contexts: CONTEXTS, ...props }, () => void api.runtime.lastError)

async function rebuild(): Promise<void> {
  const reply = await call<IdeasReply>({ type: 'ideas' })
  await api.contextMenus.removeAll()
  create({ id: MENU, title: 'Enviar ao mocha' })
  if (!reply.ok || !reply.ideas.length) {
    const title = reply.ok ? 'Nenhuma ideia no vault' : 'mocha não encontrado neste computador'
    create({ id: 'empty', parentId: MENU, title, enabled: false })
    return
  }
  // `&` marca tecla de atalho nos menus; `&&` e o caractere.
  const title = (text: string) => text.replace(/&/g, '&&')
  for (const idea of reply.ideas.slice(0, 15)) {
    if (!idea.folders.length) {
      create({ id: target(idea.slug), parentId: MENU, title: title(idea.name) })
      continue
    }
    // Ideia com pastas vira submenu: fora de pasta e cada pasta.
    const parentId = `ideia:${idea.slug}`
    create({ id: parentId, parentId: MENU, title: title(idea.name) })
    create({ id: target(idea.slug), parentId, title: 'Fora de pasta' })
    create({ id: `sep:${idea.slug}`, parentId, type: 'separator' })
    for (const folder of idea.folders.slice(0, 20)) create({ id: target(idea.slug, folder), parentId, title: title(folder) })
  }
}

/** Id de um item que envia: a ideia e a pasta (vazia: fora de pasta). */
export const target = (idea: string, folder = '') => `enviar:${JSON.stringify([idea, folder])}`
export function parseTarget(id: string): { idea: string; folder: string } | null {
  if (!id.startsWith('enviar:')) return null
  const [idea, folder] = JSON.parse(id.slice('enviar:'.length)) as [string, string]
  return { idea, folder }
}

let building = Promise.resolve()

/**
 * Clique direito "Enviar ao mocha" com as ideias, da editada mais recentemente
 * para a mais antiga. Refeito ao abrir o navegador, ao abrir o popup e depois
 * de cada envio; em fila, porque cada um apaga e recria tudo.
 */
export function buildMenus(): Promise<void> {
  const next = building.then(rebuild)
  building = next.catch(() => {})
  return next
}
