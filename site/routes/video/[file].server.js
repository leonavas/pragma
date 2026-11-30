import { error } from 'pragma/server'

const videoTypes = {
  'pragma-explainer.webm': 'video/webm',
  'pragma-explainer.mp4': 'video/mp4',
  'pragma-explainer-preview.webm': 'video/webm',
  'pragma-explainer-preview.mp4': 'video/mp4'
}

export async function GET({ params, files, request }) {
  const contentType = videoTypes[params.file]
  if (!contentType) error(404, 'Not found')
  if (!files) error(503, 'Video storage unavailable')
  const ranged = request.headers.has('range')
  const video = await files.get(`explainer/${params.file}`, ranged ? { range: request.headers } : undefined)
  if (!video) error(404, 'Not found')
  const headers = new Headers({
    'content-type': contentType,
    'accept-ranges': 'bytes',
    'etag': video.httpEtag,
    'cache-control': 'public, max-age=31536000, immutable'
  })
  if (ranged && video.range) {
    const span = video.range
    const offset = typeof span.suffix === 'number' ? video.size - span.suffix : (span.offset ?? 0)
    const length = typeof span.suffix === 'number' ? span.suffix : (span.length ?? video.size - offset)
    headers.set('content-range', `bytes ${offset}-${offset + length - 1}/${video.size}`)
    headers.set('content-length', String(length))
    return new Response(video.body, { status: 206, headers })
  }
  headers.set('content-length', String(video.size))
  return new Response(video.body, { headers })
}
