// Replacement for main-process/ipc-webcontents: "sending to the renderer"
// is a local dispatch now that menu code runs inside the renderer.
import { emitLocal } from './electron'

export function send(_webContents: unknown, channel: string, ...args: unknown[]) {
  emitLocal(channel, ...args)
}
