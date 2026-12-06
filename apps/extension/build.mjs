import { createHash } from 'node:crypto'
import { cp, readFile, readdir, rm, writeFile } from 'node:fs/promises'
import path from 'node:path'
import { build } from 'esbuild'
import { zipSync } from 'fflate'

// Mesmo nome de src/protocol.ts.
const HOST = 'app.mocha.extension'
const out = 'dist'
const ext = path.join(out, 'extension')

await rm(out, { recursive: true, force: true })
await cp('public', ext, { recursive: true })
await build({
  entryPoints: ['src/background.ts', 'src/popup.ts'],
  bundle: true,
  format: 'iife',
  target: ['chrome120', 'firefox128'],
  outdir: ext,
  logLevel: 'warning',
})
await build({
  entryPoints: ['src/host.ts'],
  bundle: true,
  platform: 'node',
  format: 'esm',
  target: 'node20',
  outfile: path.join(out, 'host', 'mocha-host.js'),
  banner: { js: "import{createRequire}from'node:module';const require=createRequire(import.meta.url);" },
  logLevel: 'warning',
})

// Firefox e Zen instalam de um .xpi: um zip com o manifest na raiz.
const files = {}
for (const entry of await readdir(ext, { recursive: true, withFileTypes: true })) {
  if (!entry.isFile()) continue
  const full = path.join(entry.parentPath, entry.name)
  files[path.relative(ext, full).split(path.sep).join('/')] = new Uint8Array(await readFile(full))
}
await writeFile(path.join(out, 'mocha.xpi'), zipSync(files))

// Manifesto do host para cada familia de navegador; o instalador troca __PATH__
// pelo executavel. O Chrome identifica a extensao pelo ID que sai da `key`.
const manifest = JSON.parse(await readFile('public/manifest.json', 'utf8'))
const digest = createHash('sha256').update(Buffer.from(manifest.key, 'base64')).digest('hex').slice(0, 32)
const chromeId = [...digest].map((c) => String.fromCharCode(97 + parseInt(c, 16))).join('')
const base = { name: HOST, description: 'Ponte entre a extensão do mocha e o vault', path: '__PATH__', type: 'stdio' }
const hosts = {
  'chromium.json': { ...base, allowed_origins: [`chrome-extension://${chromeId}/`] },
  'firefox.json': { ...base, allowed_extensions: [manifest.browser_specific_settings.gecko.id] },
}
for (const [name, content] of Object.entries(hosts)) {
  await writeFile(path.join(out, 'host', name), JSON.stringify(content, null, 2) + '\n')
}
