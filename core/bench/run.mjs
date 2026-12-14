import { execFileSync, spawn } from 'node:child_process'
import { once } from 'node:events'
import { hash } from 'node:crypto'
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { createServer } from 'node:net'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { createInterface } from 'node:readline'
import lighthouse from 'lighthouse'
import puppeteer from 'puppeteer'
import { interact, scenarios } from './flows.mjs'

const [stable, candidate] = process.argv.slice(2)
if (!stable || !candidate) throw Error('Usage: node run.mjs <stable binary> <candidate binary>')
const rounds = Number(process.env.ROUNDS ?? 3)
if (![3, 5].includes(rounds)) throw Error('ROUNDS must be 3 or 5')
const results = join(import.meta.dirname, 'results')
const root = mkdtempSync(join(tmpdir(), 'pragma-bench-'))
const servers = []
const samples = []
let browser

async function serve(label, path) {
  const bin = resolve(path)
  const version = execFileSync(bin, ['-V'], { encoding: 'utf8' }).trim()
  const digest = hash('sha256', readFileSync(bin), 'hex').slice(0, 12)
  const cwd = join(root, label)
  execFileSync(bin, ['new', label], { cwd: root })
  cpSync(join(import.meta.dirname, 'app'), cwd, { recursive: true })
  const build = execFileSync(bin, ['build'], { cwd })
  writeFileSync(join(results, label + '.txt'), build)
  const socket = createServer().listen(0, '127.0.0.1')
  await once(socket, 'listening')
  const { port } = socket.address()
  socket.close()
  await once(socket, 'close')
  const child = spawn(bin, ['serve', '--port', String(port)], { cwd, stdio: ['ignore', 'pipe', 'inherit'] })
  servers.push(child)
  const lines = createInterface({ input: child.stdout })
  const timeout = setTimeout(() => child.kill(), 30000)
  for await (const line of lines) {
    if (line.includes('pragma serve at')) {
      clearTimeout(timeout)
      return { label, version: `${version} (${digest})`, origin: 'http://127.0.0.1:' + port }
    }
  }
  clearTimeout(timeout)
  throw Error('Failed to serve ' + label)
}

async function isolated(fn) {
  const context = await browser.createBrowserContext()
  try {
    return await fn(await context.newPage())
  } finally {
    await context.close()
  }
}

async function audit(page, url, prefix) {
  const { lhr, artifacts } = await lighthouse(url, { onlyCategories: ['performance'], logLevel: 'error' }, undefined, page)
  writeFileSync(prefix + '.json', JSON.stringify(lhr))
  if (lhr.runtimeError) throw Error(lhr.runtimeError.message)
  writeFileSync(prefix + '.trace.json', JSON.stringify(artifacts.Trace))
  const value = id => lhr.audits[id].numericValue
  const metrics = {
    score: Math.round(lhr.categories.performance.score * 100),
    TBT: value('total-blocking-time'),
    LCP: value('largest-contentful-paint'),
    CLS: value('cumulative-layout-shift'),
  }
  if (lhr.categories.performance.score == null || !Object.values(metrics).every(Number.isFinite)) throw Error('Missing metrics for ' + url)
  return metrics
}

try {
  rmSync(results, { recursive: true, force: true })
  mkdirSync(results)
  const apps = [await serve('stable', stable), await serve('candidate', candidate)]
  browser = await puppeteer.launch()
  const info = { chrome: await browser.version(), versions: apps.map(app => app.version), rounds }
  console.log(info)
  for (let round = 1; round <= rounds; round++) {
    for (const [scenario, path] of Object.entries(scenarios)) {
      for (const { label, origin } of apps) {
        const name = [scenario, round, label].join('-')
        console.log(name)
        const url = origin + path
        const flow = await isolated(page => interact(page, scenario, url))
        const load = await isolated(page => audit(page, url, join(results, name)))
        samples.push({ scenario, round, label, load, flow })
        writeFileSync(join(results, 'samples.json'), JSON.stringify({ info, samples }, null, 2))
        console.log(load, flow)
      }
    }
    apps.reverse()
  }
} finally {
  await browser?.close()
  for (const server of servers) {
    if (server.kill()) await once(server, 'exit')
  }
  rmSync(root, { recursive: true, force: true })
}
