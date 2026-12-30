import type { Screen } from './schema.ts'

const SEP = ' · '

export function screenName(title: string, group?: string): { group: string; label: string } {
  if (group) {
    const prefix = group + SEP
    return { group, label: title.startsWith(prefix) ? title.slice(prefix.length) : title }
  }
  const at = title.indexOf(SEP)
  if (at < 1) return { group: title, label: title }
  return { group: title.slice(0, at), label: title.slice(at + SEP.length) }
}

export function notesTitle(notes: string): string | undefined {
  const line = notes
    .split('\n')
    .map((l) => l.trim())
    .find(Boolean)
  if (!line) return undefined
  const text = line.replace(/^#+\s*/, '').replace(/^v\d+\s*[:·–—-]?\s*/i, '')
  const title = line.startsWith('#') ? text : (text.split(/[:.]\s/)[0] ?? text)
  return title.slice(0, 80) || undefined
}

export interface ScreenGroup {
  name: string
  screens: Screen[]
}

export function screenGroups(screens: Screen[]): ScreenGroup[] {
  const groups = new Map<string, Screen[]>()
  for (const s of screens) groups.set(s.group, [...(groups.get(s.group) ?? []), s])
  return [...groups].map(([name, screens]) => ({ name, screens }))
}
