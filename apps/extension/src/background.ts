import { api, buildMenus, call, parseTarget } from './browser.ts'
import { showToast } from './page.ts'
import type { AddReply } from './protocol.ts'

api.runtime.onInstalled.addListener(() => void buildMenus())
api.runtime.onStartup.addListener(() => void buildMenus())

api.contextMenus.onClicked.addListener((info, tab) => {
  const chosen = parseTarget(String(info.menuItemId))
  if (chosen) void send(chosen.idea, chosen.folder, info, tab?.id)
})

/**
 * Imagem: ela mesma, com a origem no link em volta (um pin) ou na pagina.
 * Link ou pagina: a imagem de previa deles.
 */
async function send(idea: string, folder: string, info: chrome.contextMenus.OnClickData, tabId?: number) {
  const target =
    info.mediaType === 'image' && info.srcUrl
      ? { url: info.srcUrl, link: info.linkUrl ?? info.pageUrl }
      : { url: info.linkUrl ?? info.pageUrl ?? '' }
  await notify(tabId, 'Enviando ao mocha…', 'busy')
  const reply = await call<AddReply>({ type: 'add', idea, folder, ...target })
  if (reply.ok) {
    const where = reply.folder ? `${reply.idea} › ${reply.folder}` : reply.idea
    await notify(tabId, `${reply.existed ? 'Já estava em' : 'Enviado para'} ${where}`, 'ok')
    void buildMenus()
  } else {
    await notify(tabId, `Não deu para enviar: ${reply.error}`, 'error')
  }
}

/** Aviso na propria pagina; onde a extensao nao entra (paginas do navegador), no icone. */
async function notify(tabId: number | undefined, text: string, state: 'busy' | 'ok' | 'error') {
  if (tabId !== undefined) {
    try {
      await api.scripting.executeScript({ target: { tabId }, func: showToast, args: [text, state] })
      return
    } catch {
      /* cai no icone */
    }
  }
  if (state === 'busy') return
  await api.action.setBadgeBackgroundColor({ color: state === 'ok' ? '#c98f5a' : '#d4705a' })
  await api.action.setBadgeText({ text: state === 'ok' ? '✓' : '!' })
  await api.action.setTitle({ title: text })
  setTimeout(() => void api.action.setBadgeText({ text: '' }), 3000)
}
