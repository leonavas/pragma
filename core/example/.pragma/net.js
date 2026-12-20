import { checkBuild, fetchData, fetchLayout } from './trace.js'

let leaving = 0, K, layoutSeq = 0

const isObject = v => v !== null && typeof v === 'object'
const problem = (body, status) => ({ ...(isObject(body) ? body : { message: body == null ? `Failed to load data (HTTP ${status})` : String(body) }), ...(status && { status }) })
const embedded = doc => {
  const el = doc.getElementById('pragma-data')
  return el && JSON.parse(el.textContent)
}

function loadResult(r) {
  if (isObject(r) && Object.keys(r).length === 1 && typeof r.redirect?.location === 'string') return { redirect: r.redirect.location }
  r = isObject(r) ? r : {}
  return { data: r.data, layout: r.layout, error: r.error ? problem(r.error, r.error.status ?? 500) : null }
}

async function load(response) {
  try {
    const res = checkBuild(await response), t = await res.text()
    let r
    try { r = JSON.parse(t) } catch { r = t || null }
    if (res.status === 409 && r?.error?.code === 'stale') return K.skew(), null
    return res.ok ? loadResult(r) : { error: problem(isObject(r) && 'error' in r ? r.error : null, res.status) }
  } catch (e) {
    return leaving || e.name === 'AbortError' ? null : { error: { message: e.message, status: 500 } }
  }
}

function settle(p, result) {
  p.data = result.data
  p.page.error = result.error
  p.page.loading = false
  if (result.error) K.log.error('loader failed', { 'url.path': p.url.pathname, 'error.message': result.error.message })
}

// Embedded SSR data settles synchronously: the page script must see what the server rendered with.
function loadData(p, doc, pending) {
  const ssr = p.route.ssr && embedded(doc)
  if (ssr) {
    const r = loadResult(ssr)
    if (!r.redirect) settle(p, r)
    return Promise.resolve().then(() => K.cur === p && r.redirect && K.redirect(r.redirect, true))
  }
  p.page.loading = true
  return load(pending ?? fetchData(p.url)).then(r => {
    if (r && !r.redirect) settle(p, r)
    if (K.cur === p) return r?.redirect ? K.redirect(r.redirect, true) : K.schedule()
  })
}

function loadLayout(pending, doc) {
  const n = ++layoutSeq
  if (!pending) {
    const ssr = embedded(doc)
    if (ssr) K.layout = ssr.layout ?? null
    return
  }
  return load(pending).then(r => {
    if (!r || n !== layoutSeq) return
    if (r.redirect) return K.redirect(r.redirect, true)
    if (r.error) return K.log.error('layout load failed', { 'error.message': r.error.message })
    K.layout = r.layout ?? null
    K.schedule()
  })
}

const refreshLayout = () => K.cur?.route.layout && loadLayout(fetchLayout(K.cur.url))

export default function install(k) {
  K = k
  const on = (e, v) => addEventListener(e, () => { leaving = v })
  on('beforeunload', 1)
  on('pagehide', 1)
  on('pageshow', 0)
  K.net = { loadData, loadLayout, fetchData, fetchLayout, refreshLayout }
}
