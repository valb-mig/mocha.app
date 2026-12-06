import type { Upload } from '@mocha/core'

export const images = (list?: FileList | null) => [...(list ?? [])].filter((f) => f.type.startsWith('image/'))

export const upload = async (file: File): Promise<Upload> => ({
  name: file.name || 'colado.png',
  data: new Uint8Array(await file.arrayBuffer()),
})

/**
 * Previa pequena de uma imagem local. Decodifica a original uma vez e guarda so
 * `width` px: um `<img>` com a original mantem a foto inteira decodificada
 * (~48 MB numa de 12 MP) enquanto estiver na tela.
 */
export async function preview(file: File, width = 320): Promise<string> {
  try {
    const bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' })
    const scale = Math.min(1, width / bitmap.width)
    const canvas = document.createElement('canvas')
    canvas.width = Math.round(bitmap.width * scale)
    canvas.height = Math.round(bitmap.height * scale)
    canvas.getContext('2d')!.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
    bitmap.close()
    const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'))
    return URL.createObjectURL(blob ?? file)
  } catch {
    // SVG e formatos que o createImageBitmap nao abre: a propria imagem.
    return URL.createObjectURL(file)
  }
}
