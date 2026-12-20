import { H, D, ctx, fail } from './dom.js'
import { def, waitsForCss } from './blocks.js'

const SELF_DEPTH = 64

export default function install() {
  H.self = (el, d) => {
    if (!waitsForCss('@' + d.c)) el.append(...def(d.c, el).cloneNode(true).childNodes)
  }
  H.depth = (dir, el) => {
    if ((ctx.deep += dir) > SELF_DEPTH) fail(`<${el[D].self}> is nested more than ${SELF_DEPTH} levels inside itself: stop the recursion on data (a tree without cycles, <if>/<for> around the self call)`)
  }
}
