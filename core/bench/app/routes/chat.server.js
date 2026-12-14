export const ssr = true

function markdown(line) {
  return line.split(/(\*\*[^*]+\*\*|`[^`]+`)/).map((part, index) => ({
    index, bold: part.startsWith('**'), code: part.startsWith('`'), text: part.replace(/[*`]/g, ''),
  }))
}

export function load() {
  const messages = Array.from({ length: 40 }, (_, id) => ({
    id, parts: markdown('**Step ' + id + '**: run `pragma build` and inspect the output.'),
  }))
  return { messages }
}

export const actions = {
  answer() {
    const encoder = new TextEncoder()
    const lines = new ReadableStream({
      async start(controller) {
        for (let i = 1; i <= 20; i++) {
          controller.enqueue(encoder.encode(JSON.stringify({ text: i + ' ' }) + '\n'))
          await new Promise(resolve => setTimeout(resolve, 20))
        }
        controller.close()
      },
    })
    return new Response(lines, { headers: { 'content-type': 'application/x-ndjson' } })
  },
}
