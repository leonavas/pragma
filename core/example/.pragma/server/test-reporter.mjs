import { relative } from 'node:path'

const plain = (value) => {
  try {
    return JSON.parse(JSON.stringify(value) ?? 'null')
  } catch {
    return String(value)
  }
}

export default async function* report(events) {
  const failures = []
  let passed = 0
  let skipped = 0
  for await (const { type, data } of events) {
    if (data?.details?.type === 'suite') continue
    if (type === 'test:pass') data.skip !== undefined || data.todo !== undefined ? skipped++ : passed++
    if (type !== 'test:fail') continue
    const cause = data.details.error?.cause ?? data.details.error
    if (data.details.error?.failureType === 'subtestsFailed') continue
    const failure = { name: data.name, file: data.file ? relative(process.cwd(), data.file) : null, line: data.line ?? null, message: cause?.message ?? String(cause) }
    if (cause?.code === 'ERR_ASSERTION') Object.assign(failure, { expected: plain(cause.expected), actual: plain(cause.actual) })
    failures.push(failure)
  }
  yield JSON.stringify({ ok: failures.length === 0, passed, failed: failures.length, skipped, failures }, null, 2) + '\n'
}
