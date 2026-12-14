import { appendFileSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { scenarios } from './flows.mjs'

const dir = join(import.meta.dirname, 'results')
const read = file => JSON.parse(readFileSync(join(dir, file), 'utf8'))
const { info, samples } = read('samples.json')
const { lighthouseVersion } = read('landing-1-stable.json')
const targets = {
  score: value => value === 100,
  TBT: value => value < 50,
  LCP: value => value < 1500,
  CLS: value => value === 0,
}
const lines = [
  '## Pragma mobile performance',
  '',
  `Stable ${info.versions[0]} → candidate ${info.versions[1]} · ${info.chrome} · Lighthouse ${lighthouseVersion}`,
  '',
  `Median [min, max] from ${info.rounds} runs per version. Δ = candidate − stable. Times in ms.`,
  'Bold candidate values miss an advisory target. Aim for 100, TBT < 50 ms, LCP < 1500 ms and CLS = 0.',
]

function stats(rows, group, key, label) {
  const values = rows.filter(row => row.label === label).map(row => row[group][key]).sort((a, b) => a - b)
  if (values.length !== info.rounds || !values.every(Number.isFinite)) throw Error('Incomplete samples for ' + key)
  const median = values[Math.floor(values.length / 2)]
  const format = value => Number(value.toFixed(key === 'CLS' ? 4 : 1))
  const range = format(values[0]) === format(values.at(-1)) ? '' : ` [${format(values[0])}, ${format(values.at(-1))}]`
  return { median, text: format(median) + range, format }
}

for (const group of ['load', 'flow']) {
  lines.push('', group === 'load' ? '### Lighthouse navigation' : '### Interactions at 4× CPU slowdown', '',
    '| Scenario | Metric | Stable | Candidate | Δ |', '|---|---|---:|---:|---:|')
  for (const scenario of Object.keys(scenarios)) {
    const rows = samples.filter(row => row.scenario === scenario)
    for (const key of Object.keys(rows[0][group])) {
      const stable = stats(rows, group, key, 'stable')
      const candidate = stats(rows, group, key, 'candidate')
      const delta = stable.format(candidate.median - stable.median)
      const value = group === 'load' && !targets[key](candidate.median) ? `**${candidate.text}**` : candidate.text
      lines.push(`| ${scenario} | ${key} | ${stable.text} | ${value} | ${delta > 0 ? '+' : ''}${delta} |`)
    }
  }
}
lines.push('', 'Dispatch covers synchronous click work. Action times include waiting for the expected DOM state and two animation frames. Field INP requires real interactions.', '')
const report = lines.join('\n')
writeFileSync(join(dir, 'summary.md'), report)
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, report)
console.log(report)
