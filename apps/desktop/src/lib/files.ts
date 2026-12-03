import type { Upload } from '@mocha/core'

export const images = (list?: FileList | null) => [...(list ?? [])].filter((f) => f.type.startsWith('image/'))

export const upload = async (file: File): Promise<Upload> => ({
  name: file.name || 'colado.png',
  data: new Uint8Array(await file.arrayBuffer()),
})
