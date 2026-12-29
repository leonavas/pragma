export default function ($, $pragma) {
  $.n = 0
  $.result = ''
  $.secret = ''

  async function load() {
    $.n++
    try {
      const m = await (self.__pragmaImport ?? (f => f()))(() => import('/assets/deploy-lazy.js'))
      $.result = m.default
    } catch (e) {
      $.result = e.name === 'StaleError' ? 'stale' : 'caught'
    }
  }
  async function save() {
    $.n++
    $.result = (await $pragma.call('save', { n: $.n })).name
  }

  function mount() {
    self.__deploy = $pragma
    self.__state = $
  }

  return { load, save, mount }
}
