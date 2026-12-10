import { DEVICES, type Device } from '@mocha/core'
import { chrome, type Chrome } from './chrome.ts'
import { probe, type Report } from './probe.ts'

const TALLEST = 4000

type Tab = {
  size: { width: number; height: number }
  send: <T>(method: string, params?: object) => Promise<T>
  evaluate: <T>(expression: string) => Promise<T>
}

export type Shot = { png: string; width: number; height: number; cut: boolean }

async function evaluate<T>(browser: Chrome, sessionId: string, expression: string): Promise<T> {
  const out = await browser.send<{ result: { value?: unknown }; exceptionDetails?: { text: string; exception?: { description?: string } } }>(
    'Runtime.evaluate',
    { expression, awaitPromise: true, returnByValue: true },
    sessionId,
  )
  if (out.exceptionDetails) throw new Error(out.exceptionDetails.exception?.description ?? out.exceptionDetails.text)
  return out.result.value as T
}

async function visit<T>(url: string, device: Device, use: (tab: Tab) => Promise<T>): Promise<T> {
  const browser = chrome()
  const size = DEVICES[device]
  const { targetId } = await browser.send<{ targetId: string }>('Target.createTarget', { url: 'about:blank' })
  try {
    const { sessionId } = await browser.send<{ sessionId: string }>('Target.attachToTarget', { targetId, flatten: true })
    const tab: Tab = {
      size,
      send: (method, params) => browser.send(method, params, sessionId),
      evaluate: (expression) => evaluate(browser, sessionId, expression),
    }
    await tab.send('Emulation.setDeviceMetricsOverride', {
      width: size.width,
      height: size.height,
      deviceScaleFactor: 1,
      mobile: false,
    })
    await tab.send('Page.enable')
    const loaded = browser.until('Page.loadEventFired', sessionId)
    await tab.send('Page.navigate', { url })
    await loaded
    await tab.evaluate('document.fonts.ready.then(() => true)')
    return await use(tab)
  } finally {
    await browser.send('Target.closeTarget', { targetId }).catch(() => undefined)
  }
}

export function shot(url: string, device: Device, full: boolean): Promise<Shot> {
  return visit(url, device, async (tab) => {
    const content = full ? await tab.evaluate<number>('document.documentElement.scrollHeight') : tab.size.height
    const height = Math.min(Math.max(content, tab.size.height), TALLEST)
    const { data } = await tab.send<{ data: string }>('Page.captureScreenshot', {
      format: 'png',
      captureBeyondViewport: full,
      clip: { x: 0, y: 0, width: tab.size.width, height, scale: 1 },
    })
    return { png: data, width: tab.size.width, height, cut: content > height }
  })
}

export function inspect(url: string, device: Device): Promise<Report> {
  return visit(url, device, (tab) => tab.evaluate<Report>(`(${probe.toString()})(${tab.size.width})`))
}
