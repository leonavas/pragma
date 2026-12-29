import nodeModule from 'node:module'
import { sep } from 'node:path'
import { pathToFileURL } from 'node:url'

if (!nodeModule.registerHooks) throw new Error(`pragma test needs Node 22.15 or newer (this is ${process.version})`)

const appUrl = pathToFileURL(process.cwd() + sep).href
const runtime = { 'pragma/test': new URL('./test.js', import.meta.url).href, 'pragma/server': new URL('./http.js', import.meta.url).href }

nodeModule.registerHooks({
  resolve: (specifier, context, nextResolve) => (runtime[specifier] ? { url: runtime[specifier], shortCircuit: true } : nextResolve(specifier, context)),
  // App files are ES modules, whatever "type" package.json has.
  load: (url, context, nextLoad) => (url.startsWith(appUrl) && url.endsWith('.js') && !url.includes('/node_modules/') ? nextLoad(url, { ...context, format: 'module' }) : nextLoad(url, context)),
})

const { registerNodeHooks } = await import('./node.mjs')
registerNodeHooks()
