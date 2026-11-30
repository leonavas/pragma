const fullSources = { webm: '/video/pragma-explainer.webm?v=1', mp4: '/video/pragma-explainer.mp4?v=1' }
const previewSources = { webm: '/video/pragma-explainer-preview.webm?v=1', mp4: '/video/pragma-explainer-preview.mp4?v=1' }
const durationSeconds = 178
const posterSizes = [640, 768, 960, 1280, 1920]
const videoRatio = 16 / 9
const openScreens = 1.2
const holdScreens = 0.7
const scrollSmoothing = 0.1
const snapSmoothing = 0.16
const enterAt = 0.06
const cardRadius = 16

export function startExplainer(el, initial, publish) {
  const target = { ...initial }
  const pending = { queued: false }
  const state = new Proxy(target, {
    set(record, key, value) {
      record[key] = value
      if (!pending.queued) {
        pending.queued = true
        queueMicrotask(() => {
          pending.queued = false
          publish({ ...record })
        })
      }
      return true
    }
  })
  const actions = {}
  const part = name => el.querySelector(`.${name}`)
  const track = el
  const stage = part('stage')
  const center = part('center')
  const copy = part('copy')
  const slot = part('slot')
  const peekButton = part('peek')
  const watchButton = part('watch')
  const preview = el.querySelector('.media video')
  const full = part('full')
  const probe = part('probe')
  const thumb = part('thumb')
  const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)')
  const saveData = navigator.connection?.saveData === true

  const clamp = (value, low, high) => Math.min(high, Math.max(low, value))
  const smoothStep = (low, high, value) => {
    const ratio = clamp((value - low) / (high - low), 0, 1)
    return ratio * ratio * (3 - 2 * ratio)
  }
  const mix = (from, to, t) => from + (to - from) * t
  const mixRect = (from, to, t) => ({ x: mix(from.x, to.x, t), y: mix(from.y, to.y, t), w: mix(from.w, to.w, t), h: mix(from.h, to.h, t) })
  const fit = (width, height) => width / height > videoRatio ? { w: height * videoRatio, h: height } : { w: width, h: width / videoRatio }

  state.previewSrc = preview.canPlayType('video/webm; codecs="av01.0.08M.08"') ? previewSources.webm : previewSources.mp4
  state.fullSrc = full.canPlayType('video/webm; codecs="av01.0.08M.08, opus"') ? fullSources.webm : fullSources.mp4

  const view = {
    stageSeen: false, width: 0, height: 0, stageHeight: 0, below: false, leave: 0,
    card: { x: 0, y: 0, w: 0, h: 0 }, fitted: { x: 0, y: 0, w: 0, h: 0 }, playRect: { x: 0, y: 0, w: 0, h: 0 },
    overlayAt: { x: 0, y: 0 }, peekAt: { x: 0, y: 0 }, previewWanted: false
  }

  function measure() {
    const screenHeight = probe.offsetHeight || innerHeight
    const stageBox = stage.getBoundingClientRect()
    const copyBottom = center.getBoundingClientRect().top - stageBox.top + copy.offsetTop + copy.offsetHeight
    state.calm = reduceMotion.matches || copyBottom + 72 > screenHeight
    view.width = stage.clientWidth
    view.stageHeight = stage.clientHeight
    view.height = state.calm ? screenHeight : view.stageHeight
    state.trackHeight = state.calm ? null : view.height * (1 + openScreens + holdScreens)
    const small = view.width <= 640
    const watchWidth = watchButton.offsetWidth
    const watchHeight = watchButton.offsetHeight
    const peekWidth = peekButton.offsetWidth
    const peekHeight = peekButton.offsetHeight
    const slotBox = slot.getBoundingClientRect()
    view.card = { x: slotBox.left - stageBox.left, y: slotBox.top - stageBox.top, w: slotBox.width, h: slotBox.height }
    const card = view.card
    if (state.calm) {
      view.fitted = view.playRect = card
      view.below = true
      view.overlayAt = { x: card.x + (card.w - watchWidth) / 2, y: card.y + card.h + 22 }
    } else {
      const full = fit(view.width, view.height)
      view.fitted = { x: (view.width - full.w) / 2, y: (view.height - full.h) / 2, ...full }
      view.below = view.height - full.h >= 380
      if (view.below) view.fitted.y = Math.max(64, (view.height - full.h - 150) / 2)
      const top = small ? 56 : 64
      const side = small ? 0 : 24
      const inset = fit(view.width - side * 2, view.height - top * 2)
      view.playRect = { x: (view.width - inset.w) / 2, y: (view.height - inset.h) / 2, ...inset }
      if (view.below) {
        view.overlayAt = { x: (view.width - watchWidth) / 2, y: view.fitted.y + view.fitted.h + 28 }
        view.playRect = view.fitted
      } else {
        const pad = Math.max(20, Math.min(48, view.fitted.w * 0.03))
        view.overlayAt = { x: view.fitted.x + pad, y: Math.min(view.fitted.y + view.fitted.h, view.height) - pad - watchHeight }
      }
      const shown = Math.min(card.h, view.height - card.y)
      view.peekAt = shown >= peekHeight + 48
        ? { x: card.x + (card.w - peekWidth) / 2, y: card.y + (shown - peekHeight) / 2 }
        : { x: (view.width - peekWidth) / 2, y: view.height - peekHeight - 20 }
    }
    state.mediaWidth = view.fitted.w
    state.mediaHeight = view.fitted.h
    state.ready = true
    aim(true)
  }

  function draw(progress, playMix) {
    const eased = state.calm ? 0 : smoothStep(0, 1, progress)
    const frameBox = state.calm ? view.card : mixRect(view.card, mixRect(view.fitted, view.playRect, playMix), eased)
    const radius = cardRadius * (1 - eased)
    state.clip = { top: frameBox.y, right: view.width - frameBox.x - frameBox.w, bottom: view.stageHeight - frameBox.y - frameBox.h, left: frameBox.x }
    state.box = { x: frameBox.x, y: frameBox.y, w: frameBox.w, h: frameBox.h, scale: view.fitted.w ? frameBox.w / view.fitted.w : 1, radius }
    state.ringOpacity = state.calm ? 1 : 1 - smoothStep(0, 0.45, progress)

    const out = state.calm ? 0 : smoothStep(0, 0.16, progress)
    state.copyOpacity = 1 - out
    state.copyShift = -48 * out
    state.copyInert = out >= 0.6
    state.nightOpacity = state.calm ? 0 : smoothStep(0.06, 0.7, progress)
    const peekShown = state.calm || state.playing ? 0 : 1 - smoothStep(0, 0.1, progress)
    state.peek = { x: view.peekAt.x, y: view.peekAt.y + 8 * (1 - peekShown), opacity: peekShown, on: peekShown > 0.6 }

    const want = !state.calm && !saveData && frameBox.y < view.stageHeight - 24
    if (want !== view.previewWanted) {
      view.previewWanted = want
      if (want) startPreview()
      else preview.pause()
    }

    const shown = state.calm ? (state.playing ? 0 : 1) : smoothStep(0.7, 1, progress) * (1 - playMix)
    state.overlay = { x: view.overlayAt.x, y: view.overlayAt.y + (state.calm ? 0 : 10 * (1 - shown)), opacity: shown, on: state.calm ? !state.playing : shown > 0.85 }
    state.scrimOpacity = view.below ? 0 : shown
    state.playBar = { opacity: playMix, on: playMix > 0.5 }
  }

  const motion = { target: 0, current: 0, playTarget: 0, playCurrent: 0, frame: 0, last: 0, focusNext: null }
  const snapping = { mode: 'top', lastRaw: 0, active: false, startedAt: 0, dragging: false, passing: false, snapTimer: 0, passTimer: 0, barTimer: 0 }
  const trackTop = () => track.getBoundingClientRect().top + scrollY
  const fullY = () => trackTop() + view.height * openScreens + 4
  const rawNow = () => clamp(-track.getBoundingClientRect().top / (view.height * openScreens), 0, 1)

  function aim(jump) {
    if (state.calm) {
      motion.target = motion.current = 0
      view.leave = 0
    } else {
      const trackBox = track.getBoundingClientRect()
      const raw = clamp(-trackBox.top / (view.height * openScreens), 0, 1)
      const down = raw > snapping.lastRaw
      snapping.lastRaw = raw
      if (snapping.dragging || snapping.passing) snapping.mode = raw >= 0.999 ? 'full' : 'top'
      else if (!snapping.active) {
        const exit = Math.max(360, view.height * 0.5) / (view.height * openScreens)
        if (snapping.mode === 'top' && raw >= 0.999) snapping.mode = 'full'
        else if (snapping.mode === 'top' && down && raw > enterAt && !jump) goFull()
        else if (snapping.mode === 'full' && raw < 1 - exit) goTop()
      }
      motion.target = snapping.mode === 'full' ? 1 : raw
      view.leave = smoothStep(view.height, view.height * 0.35, Math.min(view.height, trackBox.bottom))
      if (state.playing && (snapping.mode !== 'full' || trackBox.bottom < view.height * 0.6)) stop(true)
      if (jump) motion.current = motion.target
    }
    kick()
  }

  function kick() {
    paintBar()
    if (motion.frame) return
    motion.last = performance.now()
    motion.frame = requestAnimationFrame(step)
  }

  function step(now) {
    const elapsed = Math.min(64, now - motion.last)
    motion.last = now
    const follow = state.calm ? 1 : 1 - Math.exp(-elapsed / (1000 * (snapping.active ? snapSmoothing : scrollSmoothing)))
    const followPlay = state.calm ? 1 : 1 - Math.exp(-elapsed / 110)
    motion.current += (motion.target - motion.current) * follow
    motion.playCurrent += (motion.playTarget - motion.playCurrent) * followPlay
    const done = Math.abs(motion.target - motion.current) < 0.0004 && Math.abs(motion.playTarget - motion.playCurrent) < 0.0004
    if (done) {
      motion.current = motion.target
      motion.playCurrent = motion.playTarget
    }
    draw(motion.current, motion.playCurrent)
    paintBar()
    if (motion.focusNext && motion.current > 0.985) {
      motion.focusNext.focus({ preventScroll: true })
      motion.focusNext = null
    }
    motion.frame = done ? 0 : requestAnimationFrame(step)
  }

  function snapTo(top) {
    snapping.passing = false
    clearTimeout(snapping.passTimer)
    snapping.active = true
    snapping.startedAt = performance.now()
    scrollTo({ top, behavior: 'smooth' })
    clearTimeout(snapping.snapTimer)
    snapping.snapTimer = setTimeout(endSnap, 1000)
  }

  function endSnap() {
    if (!snapping.active) return
    snapping.active = false
    clearTimeout(snapping.snapTimer)
    aim(false)
  }

  const onScrollEnd = () => {
    if (snapping.active && performance.now() - snapping.startedAt > 150) endSnap()
  }
  const holdScroll = event => {
    if (snapping.active) event.preventDefault()
  }

  function goFull(focusTarget) {
    if (state.calm) return focusTarget?.focus()
    snapping.mode = 'full'
    motion.target = 1
    snapTo(fullY())
    motion.focusNext = focusTarget || null
    kick()
  }

  function goTop() {
    snapping.mode = 'top'
    snapTo(trackTop())
  }

  function pass(delay = 700) {
    snapping.passing = true
    clearTimeout(snapping.passTimer)
    snapping.passTimer = setTimeout(endPass, delay)
  }

  function endPass() {
    if (!snapping.passing) return
    snapping.passing = false
    const raw = rawNow()
    if (!state.calm && raw > 0.001 && raw < 0.999) raw > 0.5 ? goFull() : goTop()
    else aim(false)
  }

  const onClick = event => {
    if (event.defaultPrevented || !(event.target instanceof Element)) return
    if (event.target.closest('a[href^="#"]')) pass()
  }
  const onFocusIn = event => {
    if (!stage.contains(event.target) && event.target.matches?.(':focus-visible')) pass()
  }

  const scrollBar = { thumbHeight: 0, maxY: 1, grab: 0 }

  function virtualY() {
    if (state.calm || snapping.dragging) return scrollY
    const fullTop = fullY()
    if (scrollY >= fullTop) return scrollY
    if (snapping.mode === 'full') return fullTop
    const top = trackTop()
    return top + motion.current * (fullTop - top)
  }

  function paintBar() {
    const screen = innerHeight
    const pageHeight = document.documentElement.scrollHeight
    scrollBar.maxY = Math.max(1, pageHeight - screen)
    scrollBar.thumbHeight = Math.max(40, (screen * screen) / pageHeight)
    const thumbTop = (clamp(virtualY(), 0, scrollBar.maxY) / scrollBar.maxY) * (screen - scrollBar.thumbHeight)
    state.scrollThumb = { ...state.scrollThumb, height: scrollBar.thumbHeight, y: thumbTop, hidden: pageHeight <= screen + 1 }
  }

  function wake() {
    state.scrollThumb = { ...state.scrollThumb, awake: true }
    clearTimeout(snapping.barTimer)
    snapping.barTimer = setTimeout(() => { state.scrollThumb = { ...state.scrollThumb, awake: false } }, 1100)
  }

  actions.grabThumb = event => {
    event.preventDefault()
    event.stopPropagation()
    snapping.dragging = true
    scrollBar.grab = event.clientY - thumb.getBoundingClientRect().top
    thumb.setPointerCapture(event.pointerId)
    state.scrollThumb = { ...state.scrollThumb, dragging: true }
  }
  actions.moveThumb = event => {
    if (!snapping.dragging) return
    const fraction = clamp((event.clientY - scrollBar.grab) / (innerHeight - scrollBar.thumbHeight), 0, 1)
    scrollTo({ top: fraction * scrollBar.maxY, behavior: 'instant' })
  }
  actions.dropThumb = () => {
    if (!snapping.dragging) return
    snapping.dragging = false
    state.scrollThumb = { ...state.scrollThumb, dragging: false }
    if (!state.calm) {
      const raw = rawNow()
      if (raw > 0 && raw < 1) raw > 0.5 ? goFull() : goTop()
    }
    paintBar()
  }
  actions.pageBar = event => {
    if (event.target !== event.currentTarget) return
    const thumbBox = thumb.getBoundingClientRect()
    scrollBy({ top: (event.clientY < thumbBox.top ? -1 : 1) * innerHeight * 0.9, behavior: 'smooth' })
  }

  function startPreview() {
    if (state.calm || saveData || state.playing || !view.stageSeen || !view.previewWanted) return
    preview.play().then(() => { state.posterHidden = true }).catch(() => {})
  }

  const posterObserver = new IntersectionObserver(([entry]) => {
    if (!entry.isIntersecting) return
    state.posterSrcset = posterSizes.map(width => `/explainer/pragma-explainer-${width}.jpg ${width}w`).join(', ')
    state.posterSrc = '/explainer/pragma-explainer-960.jpg'
    posterObserver.disconnect()
  }, { rootMargin: '100% 0px' })
  posterObserver.observe(stage)

  const stageObserver = new IntersectionObserver(([entry]) => {
    view.stageSeen = entry.isIntersecting
    if (view.stageSeen) startPreview()
    else preview.pause()
  }, { threshold: 0 })
  stageObserver.observe(stage)

  const preload = () => {
    if (!state.calm && !saveData) state.previewPreload = 'auto'
  }

  function play(startAt = 0) {
    if (!state.calm && motion.current < 0.95) goFull()
    state.playing = true
    motion.playTarget = state.calm ? 0 : 1
    preview.pause()
    const seek = () => {
      if (Math.abs(full.currentTime - startAt) > 0.3) full.currentTime = startAt
    }
    if (full.readyState >= 1) seek()
    else full.addEventListener('loadedmetadata', seek, { once: true })
    full.muted = false
    full.play().catch(() => {})
    full.focus({ preventScroll: true })
    kick()
  }

  function stop(byScroll) {
    if (!state.playing) return
    const stoppedAt = full.currentTime || 0
    full.pause()
    state.playing = false
    motion.playTarget = 0
    state.resumeAt = stoppedAt > 3 && stoppedAt < durationSeconds - 3 ? stoppedAt : 0
    startPreview()
    kick()
    requestAnimationFrame(measure)
    if (!byScroll) watchButton.focus({ preventScroll: true })
  }

  actions.play = play
  actions.stop = stop
  actions.ended = () => {
    stop(false)
    state.resumeAt = 0
    requestAnimationFrame(measure)
  }
  actions.overlayFocused = () => {
    if (!state.calm && (motion.current < 0.95 || track.getBoundingClientRect().bottom < view.height - 1)) goFull()
  }

  const onKeydown = event => {
    if (event.key === 'Escape' && state.playing) stop(false)
  }
  const onScroll = () => {
    preload()
    wake()
    if (snapping.passing) pass(180)
    aim(false)
  }

  addEventListener('scroll', onScroll, { passive: true })
  addEventListener('scrollend', onScrollEnd)
  addEventListener('wheel', holdScroll, { passive: false })
  addEventListener('touchmove', holdScroll, { passive: false })
  addEventListener('keydown', onKeydown)
  document.addEventListener('click', onClick)
  document.addEventListener('focusin', onFocusIn)

  const size = { width: 0, height: 0, screen: 0, frame: 0 }
  const resizeObserver = new ResizeObserver(() => {
    cancelAnimationFrame(size.frame)
    size.frame = requestAnimationFrame(() => {
      paintBar()
      if (stage.clientWidth === size.width && stage.clientHeight === size.height && probe.offsetHeight === size.screen) return
      size.width = stage.clientWidth
      size.height = stage.clientHeight
      size.screen = probe.offsetHeight
      measure()
    })
  })
  resizeObserver.observe(stage)
  resizeObserver.observe(document.body)

  const onReduceMotion = () => {
    if (state.playing) stop(true)
    measure()
    if (state.calm) {
      preview.pause()
      state.posterHidden = false
    } else startPreview()
  }
  reduceMotion.addEventListener('change', onReduceMotion)
  measure()
  document.fonts?.ready.then(measure)

  actions.destroy = () => {
    cancelAnimationFrame(motion.frame)
    cancelAnimationFrame(size.frame)
    clearTimeout(snapping.snapTimer)
    clearTimeout(snapping.passTimer)
    clearTimeout(snapping.barTimer)
    stageObserver.disconnect()
    posterObserver.disconnect()
    resizeObserver.disconnect()
    removeEventListener('scroll', onScroll)
    removeEventListener('scrollend', onScrollEnd)
    removeEventListener('wheel', holdScroll)
    removeEventListener('touchmove', holdScroll)
    removeEventListener('keydown', onKeydown)
    document.removeEventListener('click', onClick)
    document.removeEventListener('focusin', onFocusIn)
    reduceMotion.removeEventListener('change', onReduceMotion)
  }
  return actions
}
