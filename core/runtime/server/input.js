import { HttpError } from './http.js'

const MB = 1024 * 1024
const FILE_BYTES = 10 * MB
const JSON_BYTES = 10 * MB
const FILE_COUNT = 10
const ITEM_COUNT = 100
const EMAIL = /^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$/
const DAY = /^\d{4}-\d\d-\d\d$/
const CLOCK = /^([01]\d|2[0-3]):[0-5]\d(:[0-5]\d(\.\d{1,3})?)?$/

const isDay = (text) => DAY.test(text) && new Date(`${text}T00:00:00Z`).toJSON()?.slice(0, 10) === text
const isObject = (value) => value !== null && typeof value === 'object' && !Array.isArray(value) && !(value instanceof Blob)

const TEXT = {
  text: () => true,
  email: (text) => EMAIL.test(text),
  url: (text) => URL.canParse(text),
  date: isDay,
  time: (text) => CLOCK.test(text),
  'datetime-local': (text) => isDay(text.slice(0, 10)) && /[T ]/.test(text[10] ?? '') && CLOCK.test(text.slice(11)),
}

const isEmpty = (value) => value == null || value === '' || (value instanceof File && !value.name && !value.size)
const countOf = (rule) => (typeof rule.multiple === 'number' ? rule.multiple : rule.type === 'file' ? FILE_COUNT : ITEM_COUNT)

function accepts(accept, file) {
  const type = file.type.toLowerCase()
  const name = (file.name ?? '').toLowerCase()
  return accept.toLowerCase().split(',').some((part) => {
    const want = part.trim()
    if (want.startsWith('.')) return name.endsWith(want)
    return want.endsWith('/*') ? type.startsWith(want.slice(0, -1)) : type === want
  })
}

function onStep(value, { step, min = 0 }) {
  const steps = (value - min) / step
  return Math.abs(steps - Math.round(steps)) < 1e-9
}

const outside = (value, { min, max }) => (min !== undefined && value < min ? 'min' : max !== undefined && value > max ? 'max' : null)

function readText(rule, value, type) {
  if (typeof value !== 'string' || !TEXT[type](value)) return ['type']
  if (value.length < rule.minlength) return ['minlength']
  if (value.length > rule.maxlength) return ['maxlength']
  if (rule.pattern !== undefined && !new RegExp(`^(?:${rule.pattern})$`, 'v').test(value)) return ['pattern']
  return [type === 'text' ? null : outside(value, rule), value]
}

function readNumber(rule, value) {
  const number = typeof value === 'string' && value.trim() ? Number(value) : value
  if (typeof number !== 'number' || !Number.isFinite(number)) return ['type']
  if (rule.step !== undefined && !onStep(number, rule)) return ['step']
  return [outside(number, rule), number]
}

function readFile(rule, value) {
  if (!(value instanceof Blob)) return ['type']
  if (value.size > (rule.maxsize ?? FILE_BYTES)) return ['maxsize']
  return [rule.accept && !accepts(rule.accept, value) ? 'accept' : null, value]
}

function readOne(rule, value, path, problems) {
  const type = rule.type ?? 'text'
  if (type === 'object') {
    if (!isObject(value)) return void (problems[path] = 'type')
    return rule.fields ? readFields(rule.fields, value, `${path}.`, problems) : value
  }
  let read
  if (Object.hasOwn(TEXT, type)) read = readText(rule, value, type)
  else if (type === 'number') read = readNumber(rule, value)
  else if (type === 'file') read = readFile(rule, value)
  else throw new Error(`inputs: ${path} has the unknown type "${type}"`)
  const [problem, result] = read
  if (problem) problems[path] = problem
  else if (rule.options && !rule.options.includes(result)) problems[path] = 'options'
  return result
}

function readCheckbox(rule, value, path, problems) {
  const checked = value === true || value === 'on' || value === 'true'
  if (!checked && value != null && value !== false && value !== 'false') problems[path] = 'type'
  else if (!checked && rule.required) problems[path] = 'required'
  return checked
}

function readList(rule, value, path, problems) {
  const list = Array.isArray(value) ? value : isEmpty(value) ? [] : [value]
  if (!list.length && rule.required) problems[path] = 'required'
  if (list.length > countOf(rule)) return void (problems[path] = 'multiple')
  return list.map((item, i) => {
    if (isEmpty(item)) return void (problems[`${path}.${i}`] = 'required')
    return readOne(rule, item, `${path}.${i}`, problems)
  })
}

function readFields(fields, input, prefix, problems) {
  const out = {}
  for (const [name, rule] of Object.entries(fields)) {
    const path = prefix + name
    const value = Object.hasOwn(input, name) ? input[name] : undefined
    if (rule.multiple) out[name] = readList(rule, value, path, problems)
    else if (rule.type === 'checkbox') out[name] = readCheckbox(rule, value, path, problems)
    else if (!isEmpty(value)) out[name] = readOne(rule, value, path, problems)
    else if (rule.required) problems[path] = 'required'
    else if (value === '' && (rule.type ?? 'text') === 'text') out[name] = ''
  }
  return out
}

export function parseInput(fields, input) {
  if (input != null && !isObject(input)) throw new HttpError(422, { message: 'Invalid input: send an object', fields: {} })
  const problems = {}
  const out = readFields(fields, input ?? {}, '', problems)
  const list = Object.entries(problems)
  if (list.length) throw new HttpError(422, { message: `Invalid input: ${list.map(([path, problem]) => `${path} (${problem})`).join(', ')}`, fields: problems })
  return out
}

function fileBytes(fields) {
  let total = 0
  for (const rule of Object.values(fields)) {
    const count = rule.multiple ? countOf(rule) : 1
    if (rule.type === 'file') total += (rule.maxsize ?? FILE_BYTES) * count
    else if (rule.fields) total += fileBytes(rule.fields) * count
  }
  return total
}

function place(input, path, file) {
  let target = input
  for (const key of path.slice(0, -1)) {
    if (target === null || typeof target !== 'object' || !Object.hasOwn(target, key)) throw new Error('unknown path')
    target = target[key]
  }
  const last = path.at(-1)
  if (target === null || typeof target !== 'object' || !Object.hasOwn(target, last) || target[last] !== null) throw new Error('unknown path')
  target[last] = file
}

export async function readBody(request, limit, message) {
  const tooLarge = () => new HttpError(413, { message })
  if (Number(request.headers.get('content-length') ?? 0) > limit) throw tooLarge()
  if (!request.body) return ''
  const reader = request.body.getReader()
  const decoder = new TextDecoder()
  let bytes = 0
  let text = ''
  for (;;) {
    const { done, value } = await reader.read()
    if (done) return text + decoder.decode()
    bytes += value.byteLength
    // No reader.cancel(): on Node it destroys the socket before the 413 is sent.
    if (bytes > limit) throw tooLarge()
    text += decoder.decode(value, { stream: true })
  }
}

async function readParts(request, limit) {
  const tooLarge = () => new HttpError(413, { message: `The files are larger than ${Math.floor(limit / MB)} MB in total` })
  if (Number(request.headers.get('content-length') ?? 0) > limit) throw tooLarge()
  let bytes = 0
  const counter = new TransformStream({
    transform(chunk, controller) {
      bytes += chunk.byteLength
      if (bytes > limit) controller.error(new Error('too large'))
      else controller.enqueue(chunk)
    },
  })
  try {
    const parts = await new Response(request.body.pipeThrough(counter), { headers: { 'content-type': request.headers.get('content-type') } }).formData()
    const input = JSON.parse(parts.get('input'))
    for (const [i, path] of JSON.parse(parts.get('paths')).entries()) {
      const file = parts.get(`file${i}`)
      if (!(file instanceof Blob)) throw new Error('missing file')
      place(input, path, file)
    }
    return input
  } catch {
    throw bytes > limit ? tooLarge() : new HttpError(400, { message: 'Action body is not valid' })
  }
}

export async function readInput(request, fields) {
  let input = null
  if (request.headers.get('content-type')?.trim().toLowerCase().startsWith('multipart/')) {
    const files = fields ? fileBytes(fields) : 0
    if (!files) throw new HttpError(415, { message: "The action takes no files: declare a field with type: 'file' in export const inputs" })
    input = await readParts(request, files + MB)
  } else {
    const text = await readBody(request, JSON_BYTES, `The action input is larger than ${JSON_BYTES / MB} MB`)
    try {
      if (text) input = JSON.parse(text)
    } catch {
      throw new HttpError(400, { message: 'Action body is not valid JSON' })
    }
  }
  return fields ? parseInput(fields, input) : input
}
