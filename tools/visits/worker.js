// Terra's visits (toy-kit's chrome.rs `Visit`; toys/terra/src/tally.rs): each time a reader leaves a toy, the
// app sends the toy, the seconds, whether it was opened on an earlier day too, and the reader's reaction
// (loved or meh, laggy). Nothing names a person or a device; the address a request came from is used only by
// the rate limit, never stored. Kept in D1 (`terra-visits`), read by the owner's sessions, never served back.
//
// Deploy: the Cloudflare API (workers/scripts/terra-visits, a module with the bindings in tools/visits/README.md).
// Try it: curl -X POST https://terra-visits.paul-bordjadze.workers.dev/v1/visit \
//   -H 'content-type: application/json' -d '{"toy":"bats","seconds":12,"returning":false,"feel":null,"laggy":false,"platform":"web"}'

const PLATFORMS = new Set(['ios', 'android', 'web']);
const FEELS = new Set(['love', 'meh']);
const ORIGINS = new Set(['https://paulbordjadze.com', 'https://www.paulbordjadze.com']);

function cors(request) {
  const o = request.headers.get('origin');
  return ORIGINS.has(o)
    ? { 'access-control-allow-origin': o, 'access-control-allow-methods': 'POST', 'access-control-allow-headers': 'content-type', 'access-control-max-age': '86400', vary: 'origin' }
    : {};
}

/** A visit as sent, checked field by field; null if anything is off. */
function read(v) {
  if (!v || typeof v !== 'object') return null;
  const { toy, seconds, returning, feel, laggy, platform } = v;
  if (typeof toy !== 'string' || !/^[a-z0-9_-]{1,32}$/.test(toy)) return null;
  if (!Number.isInteger(seconds) || seconds < 0 || seconds > 1800) return null;
  if (typeof returning !== 'boolean' || typeof laggy !== 'boolean') return null;
  if (feel !== null && feel !== undefined && !FEELS.has(feel)) return null;
  if (!PLATFORMS.has(platform)) return null;
  const build = typeof v.build === 'string' && /^[0-9A-Za-z.-]{1,24}$/.test(v.build) ? v.build : null;
  return { toy, seconds, again: returning ? 1 : 0, feel: feel ?? null, laggy: laggy ? 1 : 0, platform, build };
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const head = cors(request);
    if (request.method === 'OPTIONS') return new Response(null, { status: 204, headers: head });
    if (request.method !== 'POST' || url.pathname !== '/v1/visit') return new Response('', { status: 404, headers: head });
    // a browser elsewhere (a local build, a check) is refused before anything is kept; the apps send no Origin
    const origin = request.headers.get('origin');
    if (origin && !ORIGINS.has(origin)) return new Response('', { status: 403 });
    const ip = request.headers.get('cf-connecting-ip') || 'none';
    const { success } = await env.LIMIT.limit({ key: ip });
    if (!success) return new Response('', { status: 429, headers: head });
    const text = await request.text();
    if (text.length > 4096) return new Response('', { status: 413, headers: head });
    let body;
    try { body = JSON.parse(text); } catch { return new Response('', { status: 400, headers: head }); }
    // one visit, or a few kept while the phone was offline
    const list = (Array.isArray(body) ? body : [body]).slice(0, 16).map(read);
    if (!list.length || list.some(v => v === null)) return new Response('', { status: 400, headers: head });
    const day = new Date().toISOString().slice(0, 10);
    await env.DB.batch(list.map(v => env.DB
      .prepare('INSERT INTO visits (day, toy, seconds, again, feel, laggy, platform, build) VALUES (?, ?, ?, ?, ?, ?, ?, ?)')
      .bind(day, v.toy, v.seconds, v.again, v.feel, v.laggy, v.platform, v.build)));
    return new Response('', { status: 204, headers: head });
  },
};
