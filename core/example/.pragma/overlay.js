import { K, reveal } from './dom.js'
import { afterMotion } from './motion.js'

const d = document, root = d.documentElement, LEAVE = Symbol(), ANCHOR = Symbol()
const anchored = CSS.supports('position-try-fallbacks', 'flip-block')
let stack = [], opener, backs = 0, pushes = 0, anchors = 0

const get = id => (typeof id == 'string' ? d.getElementById(id) : id)
const entry = el => stack.find(e => e.el == el)
const fit = (pref, a, b) => (pref ? a || !b : a && !b)

function hide(el) {
  if (el.popover) return el.hidePopover()
  if (el[LEAVE]) return
  const e = done(el)
  const leave = () => {
    if (el[LEAVE] != leave) return
    el[LEAVE] = null
    el.removeAttribute('data-leaving')
    el.inert = false
    el.close()
    refocus(el, e?.o)
  }
  el[LEAVE] = leave
  el.setAttribute('data-leaving', '')
  el.inert = true
  afterMotion(el, leave)
}

function lock() {
  const on = stack.some(e => !e.el.popover)
  if (on == root.hasAttribute('data-scroll-lock')) return
  if (on) root.setAttribute('data-scroll-lock', innerWidth > root.clientWidth ? 'gutter' : '')
  else root.removeAttribute('data-scroll-lock')
}

// history.back() is async: a pushState before its popstate would be undone, so it is deferred.
const push = () => (backs ? pushes++ : history.pushState(history.state, ''))
const back = () => (pushes ? pushes-- : (backs++, history.back()))

function add(el, o) {
  if (entry(el)) return
  stack.push({ el, o })
  push()
  lock()
}

function done(el) {
  const e = entry(el)
  if (!e) return
  stack = stack.filter(x => x != e)
  lock()
  e.r?.(e.v || 'cancel')
  e.s || back()
  return e
}

function refocus(el, o) {
  const a = d.activeElement
  if (!a || a == d.body || el.contains(a)) o?.focus()
}

function place(el, o) {
  const [side, edge] = (el.dataset.placement || 'bottom-start').split('-'), s = el.style
  s.inset = 'auto'
  if (anchored) {
    const name = (el[ANCHOR] ??= '--pa-' + anchors++)
    o.style.anchorName = name
    s.positionAnchor = name
    s.positionArea = `block-${side == 'top' ? 'start' : 'end'} span-inline-${edge == 'end' ? 'start' : 'end'}`
    s.positionTryFallbacks = 'flip-block, flip-inline, flip-block flip-inline'
    s.margin = side == 'top' ? '0 0 4px' : '4px 0 0'
    return
  }
  s.margin = s.top = s.left = 0
  const r = o.getBoundingClientRect(), h = el.offsetHeight, w = el.offsetWidth, vw = root.clientWidth
  const up = fit(side == 'top', r.top >= h + 4, r.bottom + h + 4 <= innerHeight)
  const left = fit(edge == 'end', r.right - w >= 4, r.left + w <= vw - 4) ? r.right - w : r.left
  s.top = (up ? r.top - h - 4 : r.bottom + 4) + 'px'
  s.left = Math.max(4, Math.min(left, vw - w - 4)) + 'px'
}

function onClick(ev) {
  const t = ev.target, b = t.closest('[data-open],[data-close]')
  if (t.localName == 'dialog' && t.getAttribute('role') != 'alertdialog') {
    const r = t.getBoundingClientRect(), x = ev.clientX, y = ev.clientY
    if (x < r.left || x > r.right || y < r.top || y > r.bottom) close(t)
  }
  if (!b) return
  const id = b.dataset.open
  if (id == null) return close(b.closest('dialog,[popover]'), b.value)
  const el = get(id)
  if (el?.popover) {
    ev.preventDefault()
    // As the invoker, the button does not trigger its own popover's light dismiss.
    b.popoverTargetElement = el
    if (el.matches(':popover-open')) return close(el)
  }
  open(id, b)
}

export function initOverlays() {
  const on = (t, f, c) => d.addEventListener(t, f, c)
  on('click', onClick)
  on('close', e => e.target.open || refocus(e.target, done(e.target)?.o), true)
  on('cancel', e => {
    const el = e.target
    if (el.localName == 'dialog' && e.cancelable && entry(el)) e.preventDefault(), close(el)
  }, true)
  on('beforetoggle', e => {
    const el = e.target
    if (!el.popover) return
    if (e.newState == 'open') reveal(el), add(el, opener || d.activeElement)
    else refocus(el, done(el)?.o)
    opener = null
  }, true)
}

export function open(id, o = d.activeElement) {
  const el = get(id)
  if (!el) return K.log.error('overlay not found', { 'pragma.overlay.id': id })
  reveal(el)
  if (el.popover) {
    if (el.matches(':popover-open')) return
    opener = o
    el.showPopover()
    if (o && o != d.body) place(el, o)
  } else if (!el.open || el[LEAVE]) {
    // showModal closes popovers; focus must return to their trigger.
    o = entry(o?.closest('[popover]'))?.o || o
    el[LEAVE]?.()
    el.returnValue = ''
    el.showModal()
    if (el.autofocus) {
      if (!el.hasAttribute('tabindex')) el.tabIndex = -1
      el.focus()
    }
    add(el, o)
  }
}

export function close(id, v) {
  const el = get(id), e = entry(el)
  if (!e) return
  e.v = v
  hide(el)
}

export const confirm = id => new Promise(r => {
  open(id)
  const e = entry(get(id))
  e ? (e.r = r) : r('cancel')
})

export function handlePopState() {
  stack = stack.filter(e => e.el.isConnected)
  lock()
  if (backs) {
    if (!--backs) for (; pushes; pushes--) history.pushState(history.state, '')
    return true
  }
  const e = stack.at(-1)
  if (!e) return false
  e.s = 1
  hide(e.el)
  return true
}

export function closeAll() {
  const n = stack.length - pushes, all = stack
  stack = []
  pushes = 0
  lock()
  for (const e of all) {
    e.r?.('cancel')
    e.el.popover ? e.el.hidePopover() : e.el.close()
  }
  return n
}
