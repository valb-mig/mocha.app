import { lineAt, type CoherenceIssue } from './components.ts'
import { basename } from './fs.ts'
import type { HttpGet } from './web.ts'

const API = 'https://api.iconify.design'
const ID = /^[a-z0-9-]+$/

export interface Icon {
  name: string
  file: string
  path: string
  svg: string
}

export const LIBRARIES: { prefix: string; name: string; uses: string }[] = [
  { prefix: 'mdi', name: 'Material Design Icons', uses: '@expo/vector-icons MaterialCommunityIcons, @mdi/js, vuetify' },
  { prefix: 'ic', name: 'Google Material Icons', uses: '@mui/icons-material, @expo/vector-icons MaterialIcons, Flutter Icons' },
  { prefix: 'material-symbols', name: 'Material Symbols', uses: 'Material Symbols do Google Fonts, Flutter Symbols' },
  { prefix: 'lucide', name: 'Lucide', uses: 'lucide-react, lucide-vue-next, shadcn/ui' },
  { prefix: 'tabler', name: 'Tabler Icons', uses: '@tabler/icons-react' },
  { prefix: 'ph', name: 'Phosphor', uses: '@phosphor-icons/react' },
  { prefix: 'heroicons', name: 'Heroicons', uses: '@heroicons/react, Tailwind UI' },
  { prefix: 'ri', name: 'Remix Icon', uses: 'remixicon, @remixicon/react' },
  { prefix: 'bi', name: 'Bootstrap Icons', uses: 'bootstrap-icons, react-bootstrap-icons' },
  { prefix: 'fa6-solid', name: 'Font Awesome 6 (sólido)', uses: '@fortawesome/free-solid-svg-icons' },
  { prefix: 'ion', name: 'Ionicons', uses: 'ionicons, @expo/vector-icons Ionicons' },
  { prefix: 'fluent', name: 'Fluent UI', uses: '@fluentui/react-icons' },
  { prefix: 'carbon', name: 'Carbon', uses: '@carbon/icons-react' },
  { prefix: 'iconoir', name: 'Iconoir', uses: 'iconoir-react' },
  { prefix: 'solar', name: 'Solar', uses: '' },
]

const text = (data: Uint8Array) => new TextDecoder().decode(data)

export function iconId(given: string, library?: string): { prefix: string; name: string } {
  const [prefix, name] = given.includes(':') ? given.split(':', 2) : [library ?? '', given]
  if (!prefix) throw new Error(`"${given}" sem biblioteca: use "prefixo:nome" (ex: mdi:bus) ou defina icons no tokens.json`)
  if (!ID.test(prefix) || !name || !ID.test(name)) throw new Error(`icone invalido: ${given}`)
  return { prefix, name }
}

export async function searchIcons(get: HttpGet, library: string, query: string): Promise<string[]> {
  if (!ID.test(library)) throw new Error(`biblioteca invalida: ${library}`)
  const url = `${API}/search?query=${encodeURIComponent(query)}&prefix=${library}&limit=32`
  const found = JSON.parse(text((await get(url)).data)) as { icons?: string[] }
  return found.icons ?? []
}

export async function fetchIcon(get: HttpGet, prefix: string, name: string): Promise<string> {
  const svg = text((await get(`${API}/${prefix}/${name}.svg`)).data).trim()
  if (!svg.startsWith('<svg')) throw new Error(`icone nao encontrado: ${prefix}:${name}`)
  return svg
}

export const iconName = (file: string) => basename(file, '.svg')

export function checkIcons(file: string, text: string, known: Set<string>): CoherenceIssue[] {
  return [...text.matchAll(/var\(\s*(--icon-[a-z0-9-]+)/g)]
    .filter((m) => !known.has(m[1]!))
    .map((m) => ({
      file,
      line: lineAt(text, m.index!),
      kind: 'icone' as const,
      message: `${m[1]} não existe: adicione o ícone (adicionar_icone)`,
    }))
}
