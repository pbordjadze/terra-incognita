// Terra's visits (toy-kit's chrome.rs `Visit` and play.rs `Note`; toys/terra/src/tally.rs, notes.rs): each time a
// reader leaves a toy, the app sends the toy, the seconds, whether it was opened on an earlier day too, the
// reader's reaction (loved or meh, laggy) and how it was played (counts and the frame rate: play.rs); and a few
// notes besides: each card raised on the Earth, each time the app was in front, each toy that couldn't open.
// Nothing names a person or a device; the address a request came from is used only by the rate limit, never
// stored. Kept in D1 (`terra-visits`), read by the owner's sessions, never served back.
//
// Deploy: the Cloudflare API (workers/scripts/terra-visits, a module with the bindings in tools/visits/README.md).
// Check it: node tools/visits/worker_check.mjs (a stub database; no network).
// Try it: curl -X POST https://terra-visits.paul-bordjadze.workers.dev/v1/visit \
//   -H 'content-type: application/json' -d '{"toy":"bats","seconds":12,"returning":false,"feel":null,"laggy":false,"platform":"web"}'

const PLATFORMS = new Set(['ios', 'android', 'web']);
const ORIGINS = new Set(['https://paulbordjadze.com', 'https://www.paulbordjadze.com']);
const ID = /^[a-z0-9_-]{1,32}$/;

function cors(request) {
  const o = request.headers.get('origin');
  return ORIGINS.has(o)
    ? { 'access-control-allow-origin': o, 'access-control-allow-methods': 'POST', 'access-control-allow-headers': 'content-type', 'access-control-max-age': '86400', vary: 'origin' }
    : {};
}

// Each field a row may carry: how it is read (a value off the list, a whole number up to a most, a yes/no), and
// whether a row without it is refused. A field not listed is dropped; a needed one out of its range refuses the
// row, an optional one out of range is kept as NULL.
const int = (most, min = 0) => ({ int: [min, most] });
const one = (...of) => ({ of: new Set(of) });
const BOOL = { bool: true };
const COMMON = {
  platform: { of: PLATFORMS, need: true },
  build: { re: /^[0-9A-Za-z.-]{1,24}$/, soft: true },
  os: { re: /^[0-9]{1,3}$/, soft: true },
  // (Dec 29 2026: the phone's generation by its chip on iOS, its memory's group on Android and the web's Chrome)
  tier: one('a12-a13', 'a14-a15', 'a16-a17', 'a18+', 'low', 'mem-lt4', 'mem-4-8', 'mem-8+'),
};
// (Dec 29 2026: the GPU's time for a frame, median and 1-in-20, and the hottest the phone got)
const SPEED = { gpu_ms: int(250), gpu_slow_ms: int(250), hot: int(3) };
const PLAY = {
  first_touch_ms: int(3600000), touches: int(9999), sheet: int(9999), museum: int(9999), show_me: int(9999),
  demo: one('watched', 'cut'), flips: int(9999), off: int(99), fps: int(240), slow: int(100),
  rounds: int(9999), best: int(1e12, -1e12), players: int(64), hosted: int(9999), joined: int(9999), failed: int(9999),
  ...SPEED,
};
const KINDS = {
  visit: {
    table: 'visits',
    fields: {
      toy: { re: ID, need: true }, seconds: { ...int(1800), need: true }, returning: { ...BOOL, need: true, as: 'again' },
      feel: one('love', 'meh'), laggy: { ...BOOL, need: true }, left: one('back', 'pinch', 'away'),
      wait_ms: int(3600000), close_ms: int(60000), screen: one('small', 'large'), ...PLAY, ...COMMON,
    },
  },
  card: {
    table: 'cards',
    fields: {
      toy: { re: ID, need: true }, how: { ...one('light', 'reader', 'link'), need: true }, seconds: { ...int(1800), need: true },
      opened: { ...BOOL, need: true }, warm_ms: int(3600000), ...COMMON,
    },
  },
  session: {
    table: 'sessions',
    fields: {
      seconds: { ...int(14400), need: true }, cards: { ...int(9999), need: true }, opened: { ...int(9999), need: true },
      new: { ...BOOL, need: true, as: 'first' }, screen: one('small', 'large'), touches: int(9999), first_touch_ms: int(3600000),
      fps: int(240), slow: int(100), ...SPEED, ...COMMON,
    },
  },
  trouble: {
    table: 'troubles',
    fields: { toy: { re: ID, need: true }, what: { ...one('gpu', 'gpu-late', 'error'), need: true }, ...COMMON },
  },
};

/** One field's value as kept, or undefined if it is off (null: absent). */
function field(spec, v) {
  if (v === undefined || v === null) return null;
  if (spec.bool) return typeof v === 'boolean' ? (v ? 1 : 0) : undefined;
  if (spec.int) return Number.isInteger(v) && v >= spec.int[0] && v <= spec.int[1] ? v : undefined;
  if (spec.of) return spec.of.has(v) ? v : undefined;
  if (spec.re) return typeof v === 'string' && spec.re.test(v) ? v : (spec.soft ? null : undefined);
  return undefined;
}

/** A row as sent, checked field by field: its table and its columns, or null if anything is off. */
export function read(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const k = v.kind ?? 'visit';
  if (typeof k !== 'string' || !Object.hasOwn(KINDS, k)) return null;
  const kind = KINDS[k];
  const row = {};
  for (const [name, spec] of Object.entries(kind.fields)) {
    let x = field(spec, v[name]);
    // (a needed field that is off refuses the row; an optional one is kept as unknown, the rest of the row with it)
    if (spec.need && (x === undefined || x === null)) return null;
    if (x === undefined) x = null;
    row[spec.as ?? name] = x;
  }
  return { table: kind.table, row };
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
    if (text.length > 16384) return new Response('', { status: 413, headers: head });
    let body;
    try { body = JSON.parse(text); } catch { return new Response('', { status: 400, headers: head }); }
    // one row, or a few kept while the phone was offline; a row that is off is dropped, not the rest with it
    const list = (Array.isArray(body) ? body : [body]).slice(0, 16).map(read).filter(Boolean);
    if (!list.length) return new Response('', { status: 400, headers: head });
    const day = new Date().toISOString().slice(0, 10);
    await env.DB.batch(list.map(({ table, row }) => {
      const cols = ['day', ...Object.keys(row)].map(c => `"${c}"`);
      return env.DB
        .prepare(`INSERT INTO ${table} (${cols.join(', ')}) VALUES (${cols.map(() => '?').join(', ')})`)
        .bind(day, ...Object.values(row));
    }));
    return new Response(null, { status: 204, headers: head });
  },
};
