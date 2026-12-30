import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js'
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js'
import { z } from 'zod'
import {
  DEVICES,
  DeviceSchema,
  LIBRARIES,
  TokensSchema,
  Vault,
  blendDir,
  briefingDir,
  fetchIcon,
  iconId,
  iconVar,
  searchIcons,
  ideaDir,
  referencesDir,
  safeJoin,
  screenGroups,
  type BlendVersion,
  type CoherenceIssue,
  type Comment,
  type ComponentInfo,
  type Device,
  type PartInfo,
  type Reference,
  type Screen,
} from '@mocha/core'
import { nodeFs, nodeGet, resolveVaultPath } from '@mocha/core/node'
import { release } from './chrome.ts'
import { TOPICS, brief, type Topic } from './guide.ts'
import { inspect, shot } from './render.ts'

const root = await resolveVaultPath()
const vault = new Vault(nodeFs(root))
await vault.init()

const abs = (rel: string) => path.join(root, rel)

const server = new McpServer({ name: 'mocha', version: '0.1.0' }, { instructions: brief(root) })

class Pictures {
  constructor(readonly shots: { png: string; caption: string }[]) {}
}

function ok(data: unknown) {
  if (data instanceof Pictures) {
    return {
      content: data.shots.flatMap((s) => [
        { type: 'image' as const, data: s.png, mimeType: 'image/png' },
        { type: 'text' as const, text: s.caption },
      ]),
    }
  }
  const text = typeof data === 'string' ? data : JSON.stringify(data, null, 2)
  return { content: [{ type: 'text' as const, text }] }
}

function fail(error: unknown) {
  const message = error instanceof Error ? error.message : String(error)
  return { content: [{ type: 'text' as const, text: `Erro: ${message}` }], isError: true }
}

function tool<S extends z.ZodRawShape>(
  name: string,
  description: string,
  schema: S,
  annotations: { readOnlyHint: boolean; idempotentHint?: boolean },
  run: (args: z.infer<z.ZodObject<S>>) => Promise<unknown>,
) {
  server.registerTool(
    name,
    { description, inputSchema: schema, annotations: { destructiveHint: false, ...annotations } },
    // @ts-expect-error o generico do SDK nao fecha com o nosso, mas o shape e o mesmo
    async (args: z.infer<z.ZodObject<S>>) => {
      try {
        return ok(await run(args))
      } catch (error) {
        return fail(error)
      }
    },
  )
}

const ideia = z.string().describe('slug, nome ou parte do nome da ideia')
const KIND_LABEL = { app: 'aplicacao', piece: 'peca unica' } as const
const versao = z.number().int().positive().optional().describe('numero da versao (v3 -> 3). Sem ela, a mais nova')

async function pickVersion(slug: string, version?: number): Promise<BlendVersion> {
  if (version !== undefined) return vault.getBlend(slug, version)
  const [latest] = await vault.listBlends(slug)
  if (!latest) throw new Error('esta ideia ainda nao tem blend. Use criar_blend.')
  return latest
}

const dispositivo = z
  .union([DeviceSchema, z.array(DeviceSchema).min(1)])
  .optional()
  .describe('desktop (1440px, o padrao), tablet (834px) ou mobile (390px); uma lista olha em varios de uma vez')

const devices = (given?: Device | Device[]): Device[] => (given === undefined ? ['desktop'] : [given].flat())
const arquivo = z
  .string()
  .optional()
  .describe('tela ("index.html", o padrao) ou vitrine de um componente ("componentes/botao.html")')

async function target(ideia: string, version?: number, file = 'index.html') {
  if (!file.endsWith('.html')) throw new Error(`so tela ou componente (.html): ${file}`)
  const slug = await vault.resolveIdea(ideia)
  const blend = await pickVersion(slug, version)
  const rel = safeJoin(blendDir(slug, blend.version), file)
  await vault.readBlendFile(slug, blend.version, file).catch(() => {
    throw new Error(`v${blend.version} nao tem ${file}`)
  })
  return { url: pathToFileURL(abs(rel)).href, label: `v${blend.version}/${file}` }
}

async function openComments(slug: string) {
  const blends = await vault.listBlends(slug)
  const all = await Promise.all(blends.map((b) => vault.listComments(slug, b.version)))
  return all.flat().filter((c) => !c.resolvedAt)
}

function describePart(p: PartInfo) {
  return { arquivo: `partes/${p.file}`, nome: p.name, titulo: p.title, descricao: p.description, parametros: p.params }
}

function describeComponent(c: ComponentInfo) {
  return { arquivo: `componentes/${c.file}`, nome: c.name, descricao: c.description, classes: c.classes, variantes: c.variants }
}

function describeReference(r: Reference) {
  return { arquivo: abs(r.path), nota: r.note || undefined, link: r.link }
}

/** Linhas de ler_ideia: as fora de pasta primeiro, depois cada pasta com o caminho dela. */
function describeReferences(slug: string, refs: Reference[]): string[] {
  const line = (r: Reference) =>
    `- ${abs(r.path)}${r.note ? `: ${r.note.replace(/\s+/g, ' ')}` : ''}${r.link ? ` (de ${r.link})` : ''}`
  const folders = [...new Set(refs.map((r) => r.folder))]
  return folders.flatMap((folder) => {
    const inside = refs.filter((r) => r.folder === folder)
    const head = folder
      ? `Pasta "${folder}" (${inside.length}), ${abs(referencesDir(slug, folder))}/:`
      : folders.length > 1
        ? 'Fora de pasta:'
        : 'Quadro:'
    return ['', head, ...inside.map(line)]
  })
}

/** Caminho absoluto, `Pasta/arquivo` ou so o nome (unico no quadro) -> id da referencia. */
async function findReference(slug: string, given: string): Promise<string> {
  const root = abs(referencesDir(slug))
  const rel = path.isAbsolute(given) ? path.relative(root, given).split(path.sep).join('/') : given.replace(/\\/g, '/')
  const all = await vault.listReferences(slug)
  const exact = all.find((r) => r.id === rel)
  if (exact) return exact.id
  const byName = all.filter((r) => r.file === rel.split('/').pop())
  if (byName.length === 1) return byName[0]!.id
  if (byName.length > 1) throw new Error(`"${given}" existe em mais de uma pasta: ${byName.map((r) => r.id).join(', ')}`)
  throw new Error(`referencia nao encontrada: ${given}`)
}

function describeIssue(i: CoherenceIssue) {
  return `${i.file}:${i.line} ${i.message}`
}

/** `button.botao.botao--primario "Buscar"`: o bastante para achar no HTML. */
function describeTarget(t: NonNullable<Comment['target']>) {
  const element = (e: { tag: string; classes: string[]; text: string }) =>
    [e.tag, ...e.classes].join('.') + (e.text ? ` "${e.text}"` : '')
  return {
    seletor: t.selector,
    ...(t.text ? { texto: t.text } : {}),
    ...(t.elements.length ? { elementos: t.elements.map(element) } : {}),
  }
}

const STATUS = { chosen: 'escolhida', discarded: 'descartada' } as const
const live = (screens: Screen[]) => screens.filter((s) => s.status !== 'discarded')

function describeScreens(screens: Screen[]) {
  const discarded = screens.filter((s) => s.status === 'discarded').map((s) => s.file)
  return {
    telas: screenGroups(live(screens)).map((g) => ({
      grupo: g.name,
      telas: g.screens.map((s) => ({
        arquivo: s.file,
        nome: s.label,
        ...(s.status ? { estado: STATUS[s.status] } : {}),
        ...(s.fresh ? { nova: true } : {}),
      })),
    })),
    ...(discarded.length ? { descartadas: discarded } : {}),
  }
}

function describeBlend(b: BlendVersion) {
  return {
    versao: b.version,
    ...(b.title ? { titulo: b.title } : {}),
    pasta: abs(b.path),
    criado: b.createdAt,
    baseadoEm: b.basedOn,
    ...describeScreens(b.screens),
  }
}

function describeVersion(b: BlendVersion) {
  const screens = live(b.screens)
  const fresh = screens.filter((s) => s.fresh).length
  return [
    `- v${b.version}${b.title ? ` · ${b.title}` : ''}`,
    b.basedOn ? ` (de v${b.basedOn})` : '',
    `: ${screens.length} telas`,
    fresh ? `, ${fresh} novas` : '',
  ].join('')
}

tool(
  'listar_ideias',
  'Lista as ideias do vault, da editada mais recentemente para a mais antiga.',
  {},
  { readOnlyHint: true },
  async () => {
    const ideas = await vault.listIdeas()
    return ideas.map((i) => ({
      slug: i.slug,
      nome: i.name,
      tipo: KIND_LABEL[i.kind],
      topicos: i.topicCount,
      versoes: i.versions.map((v) => `v${v}`),
      editada: i.updatedAt,
    }))
  },
)

tool(
  'buscar_ideia',
  'Acha ideias pelo nome, pelo titulo de um topico ou por texto do briefing. Use quando o usuario mencionar uma ideia no chat.',
  { consulta: z.string().min(1) },
  { readOnlyHint: true },
  async ({ consulta }) => {
    const matches = await vault.search(consulta)
    return matches.length ? matches.slice(0, 10) : `nenhuma ideia bate com "${consulta}"`
  },
)

tool(
  'ler_ideia',
  'Le a ideia inteira: briefing completo (todos os topicos em ordem), quadro de referencias, versoes do blend e caminhos no disco. Comece por aqui antes de criar ou mudar um blend.',
  { ideia },
  { readOnlyHint: true },
  async ({ ideia }) => {
    const slug = await vault.resolveIdea(ideia)
    const [summary, briefing, blends, references, images, comments] = await Promise.all([
      vault.getIdea(slug),
      vault.briefingMarkdown(slug),
      vault.listBlends(slug),
      vault.listReferences(slug),
      vault.briefingImages(slug),
      openComments(slug),
    ])
    const visuals = [
      ...describeReferences(slug, references),
      ...(images.length ? ['', 'Imagens do briefing:', ...images.map((p) => `- ${abs(p)}`)] : []),
    ].slice(1)
    return [
      `# ${summary.name}`,
      `slug: ${slug}`,
      `tipo: ${KIND_LABEL[summary.kind]}`,
      `pasta: ${abs(ideaDir(slug))}`,
      `quadro de referencias: ${abs(referencesDir(slug))}/`,
      `imagens do briefing: ${abs(briefingDir(slug))}/assets/ (caminhos no markdown sao relativos a briefing/)`,
      ...(blends.length ? ['versoes:', ...blends.map(describeVersion)] : ['versoes: nenhuma']),
      ...(comments.length ? [`comentarios abertos: ${comments.length} (ler_comentarios)`] : []),
      ...(visuals.length ? ['', '# Referencias visuais (abra e olhe antes de desenhar)', '', ...visuals] : []),
      '',
      '# Briefing',
      '',
      briefing || '(vazio)',
    ].join('\n')
  },
)

tool(
  'criar_ideia',
  'Cria uma ideia nova com um topico "Visão geral" vazio. tipo "peca" para uma peca unica (logo, icone, cartaz): o blend vira pranchas que apresentam um arquivo de assets/.',
  {
    nome: z.string().min(1),
    tipo: z.enum(['aplicacao', 'peca']).optional().describe('aplicacao (padrao): telas; peca: logo, icone, cartaz...'),
  },
  { readOnlyHint: false },
  async ({ nome, tipo }) => {
    const idea = await vault.createIdea(nome, tipo === 'peca' ? 'piece' : 'app')
    return { slug: idea.slug, nome: idea.name, tipo: KIND_LABEL[idea.kind], pasta: abs(ideaDir(idea.slug)) }
  },
)

tool(
  'escrever_topico',
  'Cria ou substitui um topico do briefing (markdown). O titulo vira o nome do arquivo.',
  { ideia, titulo: z.string().min(1), conteudo: z.string() },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, titulo, conteudo }) => {
    const slug = await vault.resolveIdea(ideia)
    const topic = await vault.writeTopic(slug, titulo, conteudo)
    return { titulo: topic.title, arquivo: abs(topic.path) }
  },
)

tool(
  'adicionar_referencia',
  'Junta uma imagem da web ao quadro de referencias da ideia. "url" pode ser a imagem ou uma pagina: de uma pagina vem a imagem de previa (og:image), e um pin do Pinterest vem no tamanho original.',
  {
    ideia,
    url: z.string().min(1).describe('link da imagem ou da pagina'),
    link: z.string().optional().describe('pagina onde a imagem esta, quando "url" e a imagem'),
    nota: z.string().optional().describe('o que aproveitar desta referencia'),
    pasta: z.string().optional().describe('pasta do quadro (contexto); criada se faltar. Sem pasta: fora de pasta'),
  },
  { readOnlyHint: false },
  async ({ ideia, url, link, nota, pasta }) => {
    const slug = await vault.resolveIdea(ideia)
    const ref = await vault.addReferenceFromUrl(slug, url, nodeGet, { link, note: nota, folder: pasta })
    return {
      arquivo: abs(ref.path),
      pasta: ref.folder || undefined,
      link: ref.link,
      nota: ref.note || undefined,
      ja_estava: ref.existed || undefined,
    }
  },
)

tool(
  'ler_referencias',
  'Le o quadro de referencias: sem pasta, as pastas (contextos) com quantas imagens tem cada uma e as imagens fora de pasta; com pasta, so as imagens dela, com nota e link. Use quando o usuario apontar um contexto.',
  { ideia, pasta: z.string().optional().describe('nome da pasta; aceita sem acento ou em minusculas') },
  { readOnlyHint: true },
  async ({ ideia, pasta }) => {
    const slug = await vault.resolveIdea(ideia)
    if (pasta) {
      const folder = await vault.resolveReferenceFolder(slug, pasta, false)
      const refs = await vault.listReferences(slug, folder)
      return { pasta: folder, caminho: abs(referencesDir(slug, folder)), imagens: refs.map(describeReference) }
    }
    const [folders, loose] = await Promise.all([vault.listReferenceFolders(slug), vault.listReferences(slug, '')])
    return {
      quadro: abs(referencesDir(slug)),
      pastas: folders.map((f) => ({ nome: f.name, imagens: f.count, caminho: abs(f.path) })),
      fora_de_pasta: loose.map(describeReference),
    }
  },
)

tool(
  'mover_referencia',
  'Leva uma imagem do quadro, com nota e link, para outra pasta. A pasta que nao existe e criada; pasta vazia ("") tira a imagem da pasta.',
  {
    ideia,
    referencia: z.string().min(1).describe('caminho da imagem (como em ler_ideia), "Pasta/arquivo.jpg" ou so o nome do arquivo'),
    pasta: z.string().describe('pasta de destino; "" para fora de pasta'),
  },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, referencia, pasta }) => {
    const slug = await vault.resolveIdea(ideia)
    const id = await findReference(slug, referencia)
    const ref = await vault.moveReference(slug, id, pasta)
    return { arquivo: abs(ref.path), pasta: ref.folder || '(fora de pasta)' }
  },
)

tool(
  'ler_blend',
  'Le o mapa de uma versao do blend: telas por grupo (com estado e quais sao novas nesta versao), componentes (nome e para que serve), partes, tokens, icones, notas, assets e os avisos de coerencia. Sem HTML: peca em arquivos o HTML do que vai ler ou mexer; componente pedido vem tambem com classes e variantes.',
  {
    ideia,
    versao,
    arquivos: z
      .array(z.string().min(1))
      .optional()
      .describe('arquivos cujo HTML vem junto, relativos a versao: "login.html", "componentes/botao.html", "partes/topo.html"'),
    incluir_html: z.boolean().optional().describe('true traz o HTML de todas as telas (menos as descartadas), componentes e partes; pesado numa versao grande'),
  },
  { readOnlyHint: true },
  async ({ ideia, versao, arquivos, incluir_html }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const [tokens, notes, files, components, parts, icons, issues, comments] = await Promise.all([
      vault.readTokens(slug, blend.version),
      vault.readNotes(slug, blend.version),
      vault.listBlendFiles(slug, blend.version),
      vault.listComponents(slug, blend.version),
      vault.listParts(slug, blend.version),
      vault.listIcons(slug, blend.version),
      vault.checkBlend(slug, blend.version),
      vault.listComments(slug, blend.version),
    ])
    const wanted = incluir_html
      ? [
          ...live(blend.screens).map((s) => s.file),
          ...components.map((c) => `componentes/${c.file}`),
          ...parts.map((p) => `partes/${p.file}`),
        ]
      : (arquivos ?? [])
    const described = new Set([
      ...blend.screens.map((s) => s.file),
      ...components.map((c) => `componentes/${c.file}`),
      ...parts.map((p) => `partes/${p.file}`),
      ...icons.map((i) => `icones/${i.file}`),
      'tokens.json',
      'tokens.css',
      'componentes.css',
      'partes.js',
      'notas.md',
      'blend.json',
      'comentarios.json',
    ])
    return {
      ...describeBlend(blend),
      notas: notes,
      tokens,
      componentes: components.map((c) => {
        const { classes, variantes, ...brief } = describeComponent(c)
        return wanted.includes(brief.arquivo) ? { ...brief, classes, variantes } : brief
      }),
      partes: parts.map(describePart),
      icones: { biblioteca: tokens.icons ?? null, variaveis: icons.map((i) => iconVar(i.name)) },
      avisos: issues.map(describeIssue),
      comentarios_abertos: comments.filter((c) => !c.resolvedAt).length,
      outros_arquivos: files.map((f) => f.file).filter((f) => !described.has(f)),
      ...(wanted.length
        ? {
            html: await Promise.all(
              wanted.map(async (file) => {
                const html = await vault.readBlendFile(slug, blend.version, file).catch(() => null)
                return html === null ? { arquivo: file, erro: 'nao existe nesta versao' } : { arquivo: file, html }
              }),
            ),
          }
        : {}),
    }
  },
)

tool(
  'criar_blend',
  'Cria a proxima versao do blend. Por padrao copia a versao mais nova (tokens, componentes, telas, assets), menos as telas descartadas; "a_partir_de": 0 comeca do modelo: tokens, um kit de componentes (base, botao, campo, caixa, alerta, modal) e uma tela que usa so eles. Numa peca unica, o modelo e a base, a prancha, assets/peca.svg e a prancha principal.',
  {
    ideia,
    a_partir_de: z.number().int().min(0).optional().describe('versao de origem; 0 = modelo vazio'),
    notas: z.string().optional().describe('o que esta versao muda (vai para notas.md); a primeira linha, "# vN · Nome", e o nome da versao'),
    kit: z
      .boolean()
      .optional()
      .describe('com a_partir_de 0: false comeca so com tokens, base.html e uma tela vazia, sem o kit de componentes'),
  },
  { readOnlyHint: false },
  async ({ ideia, a_partir_de, notas, kit }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await vault.createBlend(slug, {
      from: a_partir_de === 0 ? 'empty' : a_partir_de,
      notes: notas,
      kit,
    })
    return describeBlend(blend)
  },
)

const ESTADO = { escolhida: 'chosen', descartada: 'discarded', aberta: null } as const

tool(
  'organizar_telas',
  'Organiza as telas de uma versao: o grupo de cada uma (sem grupo, vale o comeco do <title> antes do primeiro " · ") e o estado da opcao. Escolhida marca a que o usuario quis; descartada some da lista do app, sai do verificar_blend e nao vai para a proxima versao (o arquivo fica nesta); aberta tira o estado.',
  {
    ideia,
    versao,
    telas: z
      .array(
        z.object({
          arquivo: z.string().min(1),
          grupo: z.string().optional().describe('"" volta ao grupo do <title>'),
          estado: z.enum(['escolhida', 'descartada', 'aberta']).optional(),
        }),
      )
      .min(1),
  },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, versao, telas }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const saved = await vault.organizeScreens(
      slug,
      blend.version,
      telas.map((t) => ({
        file: t.arquivo,
        ...(t.grupo !== undefined ? { group: t.grupo || null } : {}),
        ...(t.estado ? { status: ESTADO[t.estado] } : {}),
      })),
    )
    return { versao: saved.version, ...describeScreens(saved.screens) }
  },
)

tool(
  'escrever_arquivo_blend',
  'Cria ou substitui um arquivo dentro de uma versao do blend: tela (.html), componente (componentes/<nome>.html), svg ou notas.md. Caminho relativo a pasta da versao, ex: "login.html", "componentes/botao.html", "assets/logo.svg". tokens.json e validado e regenera o tokens.css; um componente regenera o componentes.css. Devolve os avisos de coerencia do arquivo.',
  {
    ideia,
    versao,
    arquivo: z.string().min(1),
    conteudo: z.string(),
  },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, versao, arquivo, conteudo }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const written = await vault.writeBlendFile(slug, blend.version, arquivo, conteudo)
    const own = path.relative(abs(blendDir(slug, blend.version)), abs(written))
    const issues = (await vault.checkBlend(slug, blend.version)).filter((i) => i.file === own)
    return { versao: blend.version, arquivo: abs(written), ...(issues.length ? { avisos: issues.map(describeIssue) } : {}) }
  },
)

tool(
  'ler_comentarios',
  'Le os comentarios de revisao que o usuario marcou nas telas: tela, dispositivo, area, o que esta sob a area e o texto. Sem versao, os abertos de todas as versoes.',
  {
    ideia,
    versao: z.number().int().positive().optional().describe('so desta versao (v3 -> 3)'),
    incluir_resolvidos: z.boolean().optional().describe('padrao false'),
  },
  { readOnlyHint: true },
  async ({ ideia, versao, incluir_resolvidos }) => {
    const slug = await vault.resolveIdea(ideia)
    const versions = versao !== undefined ? [versao] : (await vault.listBlends(slug)).map((b) => b.version)
    const out = []
    for (const v of versions) {
      const blend = await vault.getBlend(slug, v)
      const titles = new Map(blend.screens.map((s) => [s.file, s.title]))
      for (const c of await vault.listComments(slug, v)) {
        if (c.resolvedAt && !incluir_resolvidos) continue
        out.push({
          id: c.id,
          versao: v,
          tela: { arquivo: c.screen, titulo: titles.get(c.screen) ?? c.screen, caminho: abs(path.join(blend.path, c.screen)) },
          dispositivo: `${c.device} (${DEVICES[c.device].width}px de largura)`,
          area: c.area,
          ...(c.target ? { onde: describeTarget(c.target) } : {}),
          comentario: c.text,
          criado: c.createdAt,
          ...(c.resolvedAt ? { resolvido: c.resolvedAt, resposta: c.answer } : {}),
        })
      }
    }
    return out.length ? out : 'nenhum comentario aberto'
  },
)

tool(
  'resolver_comentario',
  'Marca um comentario de revisao como resolvido, com uma frase do que foi feito (o usuario le no app). Correcao feita numa versao nova: diga qual.',
  { ideia, versao: z.number().int().positive(), id: z.string().min(1), resposta: z.string().min(1) },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, versao, id, resposta }) => {
    const slug = await vault.resolveIdea(ideia)
    const c = await vault.resolveComment(slug, versao, id, true, resposta)
    return { id: c.id, versao, resolvido: c.resolvedAt, resposta: c.answer }
  },
)

tool(
  'verificar_blend',
  'Regenera o componentes.css e lista os componentes e o que foge da regra "tela arruma, componente pinta": estilo visual ou cor solta na tela, classe que nenhum componente define, controle sem componente. Rode ao terminar e depois de escrever arquivos direto no disco.',
  { ideia, versao },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, versao }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const components = await vault.buildComponents(slug, blend.version)
    const issues = await vault.checkBlend(slug, blend.version)
    return {
      versao: blend.version,
      componentes: components.map(describeComponent),
      avisos: issues.length ? issues.map(describeIssue) : 'nenhum',
      ...(components.length ? {} : { nota: 'versao sem componentes/: crie os componentes antes das telas' }),
    }
  },
)

tool(
  'definir_tokens',
  'Substitui os tokens (paleta, fontes, raios, espacos, sombras e a biblioteca de icones em icons) de uma versao e regenera o tokens.css. Mande o conjunto inteiro: o que nao vier some.',
  { ideia, versao, tokens: TokensSchema },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, versao, tokens }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const saved = await vault.writeTokens(slug, blend.version, tokens)
    return { versao: blend.version, pasta: abs(blendDir(slug, blend.version)), tokens: saved }
  },
)

tool(
  'buscar_icone',
  'Procura icones na biblioteca da versao (icons no tokens.json, um prefixo do Iconify) ou na que vier em "biblioteca". Devolve ids "prefixo:nome" para adicionar_icone. Precisa de internet.',
  {
    ideia,
    versao,
    consulta: z.string().min(1).describe('uma ideia so, em ingles: "bus", "star", "arrow right"'),
    biblioteca: z.string().optional().describe('prefixo do Iconify; sem ele, o da versao'),
  },
  { readOnlyHint: true },
  async ({ ideia, versao, consulta, biblioteca }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const library = biblioteca ?? (await vault.readTokens(slug, blend.version)).icons
    if (!library) {
      const known = LIBRARIES.map((l) => `${l.prefix} (${l.name}${l.uses ? `: ${l.uses}` : ''})`).join('; ')
      throw new Error(
        `a versao v${blend.version} nao tem biblioteca de icones. Se o projeto ja usa uma, use a mesma; senao pergunte ao usuario ou escolha e grave em icons com definir_tokens. Conhecidas: ${known}`,
      )
    }
    const found = await searchIcons(nodeGet, library, consulta)
    return { biblioteca: library, icones: found.length ? found : `nada para "${consulta}" em ${library}` }
  },
)

tool(
  'adicionar_icone',
  'Baixa um icone do Iconify para icones/<nome>.svg da versao e o expoe como var(--icon-<nome>) no tokens.css (data URI, use como mask-image num componente). "icone" e "prefixo:nome" ou so o nome na biblioteca da versao.',
  {
    ideia,
    versao,
    nome: z.string().min(1).describe('o papel do icone no design: "estrela", "fechar", "rotinas"'),
    icone: z.string().min(1).describe('"mdi:star" ou "star" (na biblioteca da versao)'),
  },
  { readOnlyHint: false, idempotentHint: true },
  async ({ ideia, versao, nome, icone }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const library = (await vault.readTokens(slug, blend.version)).icons
    const id = iconId(icone, library)
    const svg = await fetchIcon(nodeGet, id.prefix, id.name)
    const icon = await vault.addIcon(slug, blend.version, nome, svg)
    return {
      versao: blend.version,
      arquivo: abs(icon.path),
      variavel: iconVar(icon.name),
      icone: `${id.prefix}:${id.name}`,
      ...(library && library !== id.prefix ? { aviso: `a versao usa ${library}; este icone e de ${id.prefix}` } : {}),
    }
  },
)

tool(
  'guia',
  'Regras de como trabalhar no mocha, por topico: blend (tokens, componentes, telas e como conferir), peca (peca unica), comentarios (revisao) e referencias (quadro). Leia o topico antes de agir nele.',
  { topico: z.enum(Object.keys(TOPICS) as [Topic, ...Topic[]]) },
  { readOnlyHint: true },
  async ({ topico }) => TOPICS[topico],
)

tool(
  'ver_tela',
  'Print PNG de uma tela ou da vitrine de um componente, renderizada no Chrome do sistema na largura do dispositivo, como o app mostra. Use depois de escrever, para ver o que fez.',
  {
    ideia,
    versao,
    arquivo,
    dispositivo,
    inteira: z.boolean().optional().describe('a pagina toda, com a rolagem (ate 4000px de altura); sem ela, so a primeira dobra'),
  },
  { readOnlyHint: true },
  async ({ ideia, versao, arquivo, dispositivo, inteira = false }) => {
    const page = await target(ideia, versao, arquivo)
    const shots = []
    for (const device of devices(dispositivo)) {
      const s = await shot(page.url, device, inteira)
      const cut = s.cut ? ', cortada na altura' : ''
      shots.push({ png: s.png, caption: `${page.label} em ${device}, ${s.width}x${s.height}px${cut}` })
    }
    return new Pictures(shots)
  },
)

tool(
  'inspecionar_tela',
  'Mede uma tela ou vitrine de componente na largura do dispositivo e lista os problemas: rolagem lateral, conteudo fora da tela, bloco espremido abaixo do conteudo (flex que encolheu um filho com overflow), texto cortado, textos ou controles sobrepostos, imagem ou fonte que nao carregou. Cada um com seletor, texto e caixa em px.',
  { ideia, versao, arquivo, dispositivo },
  { readOnlyHint: true },
  async ({ ideia, versao, arquivo, dispositivo }) => {
    const page = await target(ideia, versao, arquivo)
    const reports = []
    for (const device of devices(dispositivo)) {
      const report = await inspect(page.url, device)
      reports.push({
        tela: page.label,
        dispositivo: device,
        ...report,
        problemas: report.problemas.length ? report.problemas : 'nenhum',
      })
    }
    return reports.length === 1 ? reports[0] : reports
  },
)

const quit = () => void release().finally(() => process.exit(0))
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP'] as const) process.once(signal, quit)
process.stdin.once('end', quit)

await server.connect(new StdioServerTransport())
