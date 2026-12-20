import { H, D, T, ctx, fail } from './dom.js'
import { parse, waitsForCss } from './blocks.js'

export default function install() {
  H.self = (el, d) => {
    if (!waitsForCss('@' + d.c)) el.append(...parse(T[1]?.d?.[d.c] ?? T[0]?.d?.[d.c] ?? fail(globalThis.__pragmaDev ? `no definition "${d.c}": the route entry is missing or out of date` : d.c), el).cloneNode(true).childNodes)
  }
  H.depth = (dir, el) => {
    if ((ctx.deep += dir) > 64) fail(globalThis.__pragmaDev ? `<${el[D].self}> is nested more than 64 levels inside itself: stop the recursion on data (a tree without cycles, <if>/<for> around the self call)` : el[D].self)
  }
}
