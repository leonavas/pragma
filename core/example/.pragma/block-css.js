const LIVE = ':not([data-pragma-pending])'

export default function applyBlockCss(K, schedule) {
  const el = document.querySelector('link[data-pragma-blocks]' + LIVE)
  if (!el) return
  const d = el.dataset, blocks = (K.cssBlocks = new Set(d.pragmaBlocks.split(' ')))
  const finish = () => {
    clearTimeout(timeout)
    if (K.cssBlocks !== blocks) return
    K.cssBlocks = null
    if (K.cssMiss) K.cssMiss = false, schedule()
  }
  const timeout = setTimeout(finish, 1500)
  el.onload = () => {
    if (el.isConnected) document.querySelector('[data-pragma-interim-css]' + LIVE)?.remove()
    finish()
  }
  el.onerror = () => {
    if (!el.isConnected) return finish()
    el.onerror = () => {
      el.onerror = null
      finish()
      K.cssLost(el)
    }
    el.onload = () => {
      if (el.isConnected) for (const part of document.querySelectorAll('[data-pragma-route-css]' + LIVE)) if (part !== el) part.remove()
      finish()
    }
    el.href = d.pragmaFullCss
  }
  const st = d.pragmaCssStatus
  if (st) el['on' + st]()
  else if (el.rel !== 'stylesheet') el.rel = 'stylesheet'
}
