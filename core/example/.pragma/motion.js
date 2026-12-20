import { H, L } from './dom.js'

const E = 'data-entering', LV = 'data-leaving'
const reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches
let leaving = [], entering = []

function timing(n) {
  const finished = []
  let ms = 0
  for (const a of n.getAnimations({ subtree: true })) {
    const end = a.effect?.getComputedTiming().endTime
    if (end < Infinity) finished.push(a.finished), ms = Math.max(ms, end - (a.currentTime ?? 0))
  }
  return [finished, ms]
}

function after([f, ms], done) {
  f.length ? Promise.race([Promise.allSettled(f), new Promise(r => setTimeout(r, ms + 50))]).then(done) : done()
}

export const afterMotion = (n, done) => (reduced() ? done() : after(timing(n), done))

function gone(n, token) {
  if (n[L] !== token) return
  n[L] = null
  H.remove(n)
  n.remove()
}

function entered(into) {
  for (const [m, done] of into.filter(n => n.hasAttribute(E)).map(n => [timing(n), () => n.removeAttribute(E)])) after(m, done)
}

function settle() {
  if (!leaving.length && !entering.length) return
  const out = leaving.filter(n => n[L]), into = entering, motion = !reduced()
  leaving = []
  entering = []
  if (motion) for (const n of out) n.removeAttribute(E), n.setAttribute(LV, ''), n.inert = true
  for (const [m, done] of out.map(n => [motion && timing(n), gone.bind(null, n, n[L])])) m ? after(m, done) : done()
  if (into.length) requestAnimationFrame(() => setTimeout(entered, 0, into))
}

export default function install() {
  H.made = (n, enter) => {
    if (enter && !reduced()) n.setAttribute(E, ''), entering.push(n)
  }
  H.drop = n => {
    n[L] ||= (leaving.push(n), {})
  }
  H.stay = n => {
    n[L] = null
    n.removeAttribute(LV)
    n.inert = false
  }
  H.done = settle
}
