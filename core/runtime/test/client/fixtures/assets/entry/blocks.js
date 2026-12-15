import { start } from '/core/page.js'
import applyBlockCss from '/core/block-css.js'
import net from '/core/net.js'
import page from '/assets/deploy.js'
import s0 from '/assets/deploy-bag.js'

const R = {
  pattern: "/blocks",
  use: [net],
  page,
  comps: {  },
  stores: { "bag": [s0] },
  t: {},
  b: {
    l0: {"b":[[0,["",["shared","bag","count"],""]]]},
    l1: {"x":2},
    p0: {"e":{"click":[["load"],[0]]}},
    p1: {"e":{"click":[["save"],[0]]}},
    p2: {"b":[[0,["",["state","n"],""]]]},
    p3: {"b":[[0,["",["state","result"],""]]]},
    p4: {"b":[[0,["",["page","stale"],""]]]},
  },
}
export default R
start(R, applyBlockCss)
