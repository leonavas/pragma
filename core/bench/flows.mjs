export const scenarios = {
  landing: '/',
  dashboard: '/dashboard',
  list: '/list',
  chat: '/chat',
  components: '/components',
}

export async function interact(page, name, url) {
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  await page.setViewport({ width: 412, height: 823, deviceScaleFactor: 1.75, isMobile: true, hasTouch: true })
  await page.emulateCPUThrottling(4)
  await page.goto(url, { waitUntil: 'networkidle0' })
  const metrics = await page.evaluate(async scenario => {
    const results = {}
    const find = selector => document.querySelector(selector)
    const count = selector => document.querySelectorAll(selector).length
    const frame = () => new Promise(resolve => requestAnimationFrame(resolve))
    async function until(condition, label) {
      const start = performance.now()
      while (!condition()) {
        if (performance.now() - start > 10000) throw Error('Timed out waiting for ' + label)
        await frame()
      }
    }

    async function click(selector, label, complete) {
      const button = find(selector)
      await until(() => button && !button.disabled, selector)
      await frame()
      const start = performance.now()
      button.click()
      results[label + ' dispatch'] = performance.now() - start
      await until(complete, label)
      await frame()
      await frame()
      results[label] = performance.now() - start
    }

    if (scenario === 'landing') {
      const video = find('video')
      await video.play()
      await until(() => video.currentTime > 0 && find('output').textContent === '1', 'video')
      video.pause()
      await click('a[href="/dashboard"]', 'SPA', () => location.pathname === '/dashboard' && count('.bar') === 312)
    } else if (scenario === 'dashboard') {
      await until(() => count('.bar') === 312, 'charts')
      await click('main button', 'filter', () => count('.bar') === 156)
    } else if (scenario === 'list') {
      await until(() => count('main li') === 2000, 'list')
      const last = find('main li:last-child')
      await click('main button', 'reverse', () => find('main li') === last && find('main li:last-child').textContent.trim() === 'Record 0')
      const bottom = document.documentElement.scrollHeight - innerHeight
      let previous = await frame()
      let worst = 0
      for (let i = 1; i <= 30; i++) {
        scrollTo(0, bottom * i / 30)
        const current = await frame()
        worst = Math.max(worst, current - previous)
        previous = current
      }
      if (scrollY < bottom - 1) throw Error('Scroll did not reach the end')
      results['slowest scroll frame'] = worst
    } else if (scenario === 'chat') {
      await until(() => count('main .font-bold') === 40, 'Markdown')
      const output = find('output')
      const start = performance.now()
      await click('main button', 'first chunk', () => output.textContent.startsWith('1 '))
      await until(() => output.textContent.trim().endsWith(' 20'), 'last chunk')
      results.stream = performance.now() - start
    } else if (scenario === 'components') {
      await until(() => count('section output') === 300, 'counters')
      await click('section button', 'increment', () => find('section output').textContent === '1')
      await click('main > button', 'modal', () => find('dialog[open] p')?.textContent.trim() === 'Total: 300')
      await click('dialog button', 'close', () => !find('dialog[open]'))
      if (find('section output').textContent !== '1') throw Error('Counter lost its state')
    }
    return results
  }, name)
  if (errors.length) throw Error(errors.join('\n'))
  return metrics
}
