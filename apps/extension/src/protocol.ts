/** Nome do host de native messaging; o mesmo em build.mjs e nos manifestos instalados. */
export const HOST = 'app.mocha.extension'

export interface IdeaItem {
  slug: string
  name: string
  /** Pastas do quadro de referencias. */
  folders: string[]
}

export type Request =
  | { type: 'ideas' }
  /** `url` e a imagem ou uma pagina (vem a imagem de previa dela); `link`, a pagina de origem. */
  | { type: 'add'; idea: string; url: string; link?: string; note?: string; folder?: string }

export interface IdeasReply {
  ok: true
  ideas: IdeaItem[]
}

export interface AddReply {
  ok: true
  file: string
  /** Nome da ideia, para o aviso. */
  idea: string
  folder: string
  existed: boolean
}

export interface ErrorReply {
  ok: false
  error: string
  /** O navegador nao achou o host: falta rodar o instalador. */
  missing?: boolean
}
