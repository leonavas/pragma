let frames = [], frameReq = 0

function frame(fn) {
  frames.push(fn)
  frameReq ||= requestAnimationFrame(t => {
    frameReq = 0
    const f = frames
    frames = []
    for (const fn of f) try { fn(t) } catch (e) { reportError(e) }
  })
  return () => {
    const i = frames.indexOf(fn)
    if (i >= 0) frames.splice(i, 1)
  }
}

export default function install(K) {
  K.frame = frame
}
