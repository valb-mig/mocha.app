import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js'
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js'
import { z } from 'zod'
import {
  DEVICES,
  DeviceSchema,
  TokensSchema,
  Vault,
  blendDir,
  briefingDir,
  ideaDir,
  referencesDir,
  safeJoin,
  type BlendVersion,
  type CoherenceIssue,
  type Comment,
  type ComponentInfo,
  type Reference,
} from '@mocha/core'
import { nodeFs, nodeGet, resolveVaultPath } from '@mocha/core/node'
import { release } from './chrome.ts'
import { inspect, shot } from './render.ts'

const root = await resolveVaultPath()
const vault = new Vault(nodeFs(root))
await vault.init()

const abs = (rel: string) => path.join(root, rel)

const INSTRUCTIONS = `
mocha.app organiza design de aplicacoes web por ideia. Tudo e arquivo real no vault ${root}.

Estrutura de uma ideia (ideias/<slug>/):
- ideia.json: nome, ordem dos topicos e o tipo (kind): "app", uma aplicacao com telas (o padrao), ou "piece",
  uma peca unica: logo, icone, cartaz, ilustracao. ler_ideia diz qual e.
- briefing/*.md: topicos do briefing escritos pelo usuario (referencias, publico, telas, regras). Imagens em briefing/assets/.
- referencias/: quadro de referencias visuais (estilo Pinterest), uma imagem por arquivo. O usuario separa o quadro
  em pastas, uma por contexto (referencias/Checkout/, referencias/Tipografia/...): um nivel so, e as imagens fora de
  pasta ficam na raiz. Cada pasta tem o seu referencias.json com a nota e o link de origem de cada imagem
  ({"arquivo.jpg": {"note": "...", "link": "https://..."}}).
  ler_ideia lista as imagens agrupadas por pasta, com nota e link, e as do briefing. Sem pastas, abra e olhe todas antes
  de desenhar. Com pastas, o nome diz o contexto: olhe as fora de pasta e as das pastas que tocam no que vai desenhar.
  Se o usuario apontar uma pasta ("usa as referencias de Checkout"), use so ela: ler_referencias com a pasta.
  Achou referencia pesquisando na web? Junte com adicionar_referencia (link de imagem ou de pagina), com uma nota
  dizendo o que aproveitar dela e, havendo pastas, na do contexto. Pediram para organizar o quadro? mover_referencia
  leva uma imagem (com nota e link) para outra pasta, criando a pasta se faltar.
- blends/vN/: cada versao do blend, que e o design feito a partir do briefing, em tres camadas:
  1. tokens.json: paleta (colors), fontes (fonts), raios (radii), espacos (spacing), sombras (shadows).
     tokens.css e GERADO a partir dele: nunca edite a mao; use definir_tokens.
  2. componentes/<nome>.html: um arquivo por componente (botao, campo, caixa, alerta, modal, cabecalho, card...).
     componentes.css e GERADO juntando o CSS de todos: nunca edite a mao.
  3. *.html: as telas, uma por arquivo (index.html primeiro). O <title> vira o nome da tela no app.
  - notas.md: o que mudou nesta versao. assets/: svgs, imagens e fontes da versao.

Componentes (obrigatorio: e o que deixa o design coerente):
- A tela so arruma; quem pinta e o componente. O <style> de uma tela so faz layout: display, grid, flex, gap,
  margin, padding, width/height, position, overflow, media queries. Cor, fundo, borda, raio, sombra, fonte,
  opacidade, transicao e animacao moram num componente.
- Um componente e um HTML com:
  <title>Botao</title> (o nome) e <meta name="description" content="..."> (para que serve, quando usar);
  <link rel="stylesheet" href="../tokens.css"> e <link rel="stylesheet" href="../componentes.css">;
  <style data-componente> com o CSS, so com var(--*) dos tokens, classes .nome, .nome__parte, .nome--variante;
  no <body>, cada variante e estado num <section data-variante="Primario">exemplo</section>. O app mostra o
  arquivo como vitrine, com o nome de cada secao.
- base.html e o componente da pagina: reset, body, titulos, texto e o color-scheme (dark ou light), que as barras
  de rolagem e os controles nativos seguem. Vem primeiro no componentes.css.
- Precisou de algo visual que nao existe? Crie ou estenda o componente antes, depois use na tela.
  Repetiu o mesmo arranjo de pecas em duas telas? Isso tambem e um componente.
- verificar_blend lista o que foge disso: estilo visual ou cor solta na tela, classe que nenhum componente define,
  <button>/<input>/<select>/<textarea>/<dialog> sem classe de componente, tela sem link para componentes.css.
  escrever_arquivo_blend ja devolve os avisos do arquivo escrito. Termine sem avisos.
- Escreveu arquivos direto no disco, sem o MCP? Rode verificar_blend: ele regenera o componentes.css.
- Versao sem componentes/ e do jeito antigo e nao recebe avisos. Ao criar a proxima versao a partir dela,
  comece extraindo os componentes que as telas repetem.

Ao montar ou editar um blend:
- Cada tela linka tokens.css e componentes.css e usa so var(--color-*), var(--font-*), var(--radius-*),
  var(--space-*), var(--shadow-*). O nome do token vira a variavel: color "on-primary" -> --color-on-primary.
- HTML sem build e sem framework: CSS em <style>, JS pequeno inline se precisar.
- Pensado pra ser reimplementado por outro agente noutra stack.
- O app mostra cada tela em desktop (1440px), tablet (834px) e celular (390px). Ideia multiplataforma:
  a mesma tela responde a largura com media queries, em vez de um arquivo por dispositivo.
- Mudanca grande = versao nova (criar_blend copia a mais nova). Ajuste pequeno = editar a versao atual.
- Escreva em notas.md o que mudou e por que.

Peca unica (kind "piece"):
- O entregavel e um arquivo em assets/ (logo.svg, simbolo.svg, icone.svg...): SVG limpo, so formas (texto em curvas,
  nada de fonte), viewBox justo, cores da marca. E o arquivo que sai do mocha e vai para o mundo.
- As telas viram pranchas que apresentam a peca, em 1440x900 e sem moldura de dispositivo: index.html com a peca em
  destaque e uma frase com a ideia por tras; depois construcao (grade, proporcoes, de onde vem cada forma), variacoes
  (positivo, negativo, monocromatica, reduzida, tamanho minimo) e aplicacoes (cartao, icone de app, fachada...).
  As pranchas seguem o nome do arquivo depois do index.html: numere para ordenar (02-construcao.html, 03-variacoes.html).
- tokens.json tem as cores e fontes da marca; componentes/ tem o que as pranchas usam (prancha, amostra de cor,
  mockups). A regra "a tela arruma, o componente pinta" vale igual.
- Nao sabe nada da marca alem do nome? Escreva no briefing as premissas que usou, para o usuario corrigir.

Comentarios de revisao:
- No app, o usuario marca areas das telas e escreve o que corrigir. Cada comentario fica na versao comentada
  (blends/vN/comentarios.json) com a tela, o dispositivo e o que esta sob a area: seletor e texto do elemento que a
  cobre (o texto diz qual de varios iguais) e os elementos de dentro. A area vem em px do conteudo que rola, na largura
  do dispositivo; com fixed, num pedaco que nao rola (cabecalho fixo, painel lateral), em px da janela.
- ler_ideia e ler_blend dizem quantos estao abertos. Antes de mexer num blend, leia com ler_comentarios e trate cada um.
- Corrigiu? resolver_comentario com uma frase do que mudou (o usuario le no app). Correcao grande vira versao nova:
  resolva na versao comentada dizendo em qual versao ficou. Nao concordou ou ficou em duvida? Resolva explicando,
  ou deixe aberto e pergunte ao usuario.

O usuario menciona ideias pelo nome no chat: use buscar_ideia ou passe o nome direto no parametro "ideia"
(aceita slug, nome ou um pedaco do nome). Nada aqui apaga arquivo; nao precisa pedir confirmacao.
`.trim()

const server = new McpServer({ name: 'mocha', version: '0.1.0' }, { instructions: INSTRUCTIONS })

class Picture {
  constructor(
    readonly png: string,
    readonly caption: string,
  ) {}
}

function ok(data: unknown) {
  if (data instanceof Picture) {
    return {
      content: [
        { type: 'image' as const, data: data.png, mimeType: 'image/png' },
        { type: 'text' as const, text: data.caption },
      ],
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

const dispositivo = DeviceSchema.optional().describe('desktop (1440px, o padrao), tablet (834px) ou mobile (390px)')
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

function describeBlend(b: BlendVersion) {
  return {
    versao: b.version,
    pasta: abs(b.path),
    criado: b.createdAt,
    baseadoEm: b.basedOn,
    telas: b.screens.map((s) => ({ arquivo: s.file, titulo: s.title })),
  }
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
      `versoes: ${blends.map((b) => `v${b.version}`).join(', ') || 'nenhuma'}`,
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
  'Le uma versao do blend: telas e componentes (HTML completo), tokens, notas, lista de arquivos e os avisos de coerencia.',
  {
    ideia,
    versao,
    incluir_html: z.boolean().optional().describe('padrao true; false devolve so a lista de telas'),
  },
  { readOnlyHint: true },
  async ({ ideia, versao, incluir_html }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await pickVersion(slug, versao)
    const [tokens, notes, files, components, issues, comments] = await Promise.all([
      vault.readTokens(slug, blend.version),
      vault.readNotes(slug, blend.version),
      vault.listBlendFiles(slug, blend.version),
      vault.listComponents(slug, blend.version),
      vault.checkBlend(slug, blend.version),
      vault.listComments(slug, blend.version),
    ])
    const screens =
      incluir_html === false
        ? undefined
        : await Promise.all(
            blend.screens.map(async (s) => ({
              arquivo: s.file,
              titulo: s.title,
              html: await vault.readBlendFile(slug, blend.version, s.file),
            })),
          )
    return {
      ...describeBlend(blend),
      notas: notes,
      tokens,
      componentes: await Promise.all(
        components.map(async (c) => ({
          ...describeComponent(c),
          ...(incluir_html === false ? {} : { html: await vault.readBlendFile(slug, blend.version, `componentes/${c.file}`) }),
        })),
      ),
      avisos: issues.map(describeIssue),
      comentarios_abertos: comments.filter((c) => !c.resolvedAt).length,
      arquivos: files.map((f) => f.file),
      ...(screens ? { html: screens } : {}),
    }
  },
)

tool(
  'criar_blend',
  'Cria a proxima versao do blend. Por padrao copia a versao mais nova (tokens, componentes, telas, assets); "a_partir_de": 0 comeca do modelo: tokens, um kit de componentes (base, botao, campo, caixa, alerta, modal) e uma tela que usa so eles. Numa peca unica, o modelo e a base, a prancha, assets/peca.svg e a prancha principal.',
  {
    ideia,
    a_partir_de: z.number().int().min(0).optional().describe('versao de origem; 0 = modelo vazio'),
    notas: z.string().optional().describe('o que esta versao muda (vai para notas.md)'),
  },
  { readOnlyHint: false },
  async ({ ideia, a_partir_de, notas }) => {
    const slug = await vault.resolveIdea(ideia)
    const blend = await vault.createBlend(slug, {
      from: a_partir_de === 0 ? 'empty' : a_partir_de,
      notes: notas,
    })
    return describeBlend(blend)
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
  'Substitui os tokens (paleta, fontes, raios, espacos, sombras) de uma versao e regenera o tokens.css. Mande o conjunto inteiro: o que nao vier some.',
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
  async ({ ideia, versao, arquivo, dispositivo = 'desktop', inteira = false }) => {
    const page = await target(ideia, versao, arquivo)
    const s = await shot(page.url, dispositivo, inteira)
    const cut = s.cut ? ', cortada na altura' : ''
    return new Picture(s.png, `${page.label} em ${dispositivo}, ${s.width}x${s.height}px${cut}`)
  },
)

tool(
  'inspecionar_tela',
  'Mede uma tela ou vitrine de componente na largura do dispositivo e lista os problemas: rolagem lateral, conteudo fora da tela, bloco espremido abaixo do conteudo (flex que encolheu um filho com overflow), texto cortado, textos ou controles sobrepostos, imagem ou fonte que nao carregou. Cada um com seletor, texto e caixa em px.',
  { ideia, versao, arquivo, dispositivo },
  { readOnlyHint: true },
  async ({ ideia, versao, arquivo, dispositivo = 'desktop' }) => {
    const page = await target(ideia, versao, arquivo)
    const report = await inspect(page.url, dispositivo)
    return {
      tela: page.label,
      dispositivo,
      ...report,
      problemas: report.problemas.length ? report.problemas : 'nenhum',
    }
  },
)

const quit = () => void release().finally(() => process.exit(0))
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP'] as const) process.once(signal, quit)
process.stdin.once('end', quit)

await server.connect(new StdioServerTransport())
