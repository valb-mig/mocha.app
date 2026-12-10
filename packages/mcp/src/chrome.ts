import { spawn, spawnSync, type ChildProcess } from 'node:child_process'
import { once } from 'node:events'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import path from 'node:path'
import type { Readable, Writable } from 'node:stream'
import { setTimeout as sleep } from 'node:timers/promises'

const BINARIES = ['google-chrome-stable', 'google-chrome', 'chromium', 'chromium-browser', 'brave-browser', 'brave', 'microsoft-edge']
const IDLE = 120_000
const WAIT = 20_000
const GRACE = 2_000

type Message = { id?: number; method?: string; params?: Record<string, unknown>; result?: unknown; error?: { message: string }; sessionId?: string }
type Pending = { resolve: (v: unknown) => void; reject: (e: Error) => void }
type Listener = (msg: Message) => void

function locate(): string {
  const given = process.env.MOCHA_CHROME
  if (given) return given
  const finder = process.platform === 'win32' ? 'where' : 'which'
  for (const name of BINARIES) {
    const found = spawnSync(finder, [name], { encoding: 'utf8' })
    const line = found.status === 0 ? found.stdout.split(/\r?\n/)[0]?.trim() : ''
    if (line) return line
  }
  throw new Error(
    `nenhum Chrome ou Chromium no sistema (procurei ${BINARIES.join(', ')}). Instale um deles ou aponte o executavel em MOCHA_CHROME.`,
  )
}

export class Chrome {
  private seq = 0
  private buffer = ''
  private pending = new Map<number, Pending>()
  private listeners = new Set<Listener>()

  private constructor(
    private child: ChildProcess,
    private profile: string,
  ) {
    const output = child.stdio[4] as Readable
    const input = child.stdio[3] as Writable
    output.setEncoding('utf8')
    output.on('data', (chunk: string) => this.read(chunk))
    input.on('error', () => undefined)
    child.on('exit', () => this.fail(new Error('o Chrome fechou')))
  }

  static open(): Chrome {
    const profile = mkdtempSync(path.join(tmpdir(), 'mocha-chrome-'))
    const child = spawn(
      locate(),
      [
        '--headless=new',
        '--remote-debugging-pipe',
        `--user-data-dir=${profile}`,
        '--no-first-run',
        '--no-default-browser-check',
        '--disable-gpu',
        '--hide-scrollbars',
        '--mute-audio',
        'about:blank',
      ],
      { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] },
    )
    return new Chrome(child, profile)
  }

  send<T = Record<string, unknown>>(method: string, params: object = {}, sessionId?: string): Promise<T> {
    const id = ++this.seq
    const input = this.child.stdio[3] as Writable
    return new Promise<T>((resolve, reject) => {
      this.pending.set(id, { resolve: resolve as (v: unknown) => void, reject })
      input.write(JSON.stringify({ id, method, params, sessionId }) + '\0')
    })
  }

  until(method: string, sessionId: string): Promise<void> {
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.listeners.delete(listener)
        reject(new Error(`a pagina nao terminou de carregar em ${WAIT / 1000}s`))
      }, WAIT)
      const listener: Listener = (msg) => {
        if (msg.method !== method || msg.sessionId !== sessionId) return
        clearTimeout(timer)
        this.listeners.delete(listener)
        resolve()
      }
      this.listeners.add(listener)
    })
  }

  async close() {
    this.child.removeAllListeners('exit')
    if (this.child.exitCode === null) {
      const exited = once(this.child, 'exit')
      this.send('Browser.close').catch(() => undefined)
      await Promise.race([exited, sleep(GRACE)])
      this.child.kill()
    }
    rmSync(this.profile, { recursive: true, force: true })
  }

  private read(chunk: string) {
    this.buffer += chunk
    let end = this.buffer.indexOf('\0')
    while (end >= 0) {
      const msg = JSON.parse(this.buffer.slice(0, end)) as Message
      this.buffer = this.buffer.slice(end + 1)
      this.route(msg)
      end = this.buffer.indexOf('\0')
    }
  }

  private route(msg: Message) {
    if (msg.id === undefined) {
      for (const listener of this.listeners) listener(msg)
      return
    }
    const waiting = this.pending.get(msg.id)
    if (!waiting) return
    this.pending.delete(msg.id)
    if (msg.error) waiting.reject(new Error(msg.error.message))
    else waiting.resolve(msg.result)
  }

  private fail(error: Error) {
    for (const waiting of this.pending.values()) waiting.reject(error)
    this.pending.clear()
    shared = null
  }
}

let shared: Chrome | null = null
let idle: NodeJS.Timeout | undefined

export function chrome(): Chrome {
  shared ??= Chrome.open()
  clearTimeout(idle)
  idle = setTimeout(() => void release(), IDLE).unref()
  return shared
}

export async function release() {
  const current = shared
  shared = null
  clearTimeout(idle)
  await current?.close()
}
