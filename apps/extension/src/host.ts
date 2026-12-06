import { Vault } from '@mocha/core'
import { nodeFs, nodeGet, resolveVaultPath } from '@mocha/core/node'
import type { AddReply, ErrorReply, IdeasReply, Request } from './protocol.ts'

/*
 * Host de native messaging. O navegador roda este script a cada mensagem da
 * extensao e conversa por stdin/stdout, cada JSON precedido do tamanho em u32
 * (little-endian nas maquinas que o mocha roda). Escreve direto no vault, como
 * o MCP: funciona com o app fechado, e o app aberto ve a mudanca pelo watcher.
 * Nada pode ir para o stdout alem da resposta.
 */

function read(): Promise<Request> {
  return new Promise((resolve, reject) => {
    let buf = Buffer.alloc(0)
    process.stdin.on('data', (chunk: Buffer) => {
      buf = Buffer.concat([buf, chunk])
      if (buf.length < 4) return
      const size = buf.readUInt32LE(0)
      if (buf.length >= 4 + size) resolve(JSON.parse(buf.subarray(4, 4 + size).toString('utf8')) as Request)
    })
    process.stdin.on('end', () => reject(new Error('o navegador fechou a conexão sem mensagem')))
  })
}

function reply(message: IdeasReply | AddReply | ErrorReply): Promise<void> {
  const body = Buffer.from(JSON.stringify(message))
  const head = Buffer.alloc(4)
  head.writeUInt32LE(body.length)
  return new Promise((resolve) => process.stdout.write(Buffer.concat([head, body]), () => resolve()))
}

async function handle(request: Request): Promise<IdeasReply | AddReply> {
  const vault = new Vault(nodeFs(await resolveVaultPath()))
  if (request.type === 'ideas') {
    const ideas = await vault.listIdeas()
    const folders = await Promise.all(ideas.map((i) => vault.listReferenceFolders(i.slug)))
    return { ok: true, ideas: ideas.map((i, n) => ({ slug: i.slug, name: i.name, folders: folders[n]!.map((f) => f.name) })) }
  }
  const slug = await vault.resolveIdea(request.idea)
  const ref = await vault.addReferenceFromUrl(slug, request.url, nodeGet, {
    link: request.link,
    note: request.note,
    folder: request.folder,
  })
  const { name } = await vault.readMeta(slug)
  return { ok: true, file: ref.file, idea: name, folder: ref.folder, existed: ref.existed }
}

try {
  await reply(await handle(await read()))
} catch (error) {
  await reply({ ok: false, error: error instanceof Error ? error.message : String(error) })
}
process.exit(0)
