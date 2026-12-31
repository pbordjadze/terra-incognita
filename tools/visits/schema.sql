-- Terra's visits (tools/visits/worker.js): one row a time in a toy, and one a note (a card, a time in front, a
-- toy that couldn't open). Day only, no time of day, no id. A new database takes this whole; the one live since
-- Nov 30 2026 takes migrations/ in order.
CREATE TABLE IF NOT EXISTS visits (
  day TEXT NOT NULL,          -- UTC date the visit arrived
  toy TEXT NOT NULL,          -- toy id (toys/terra/src/doors.rs)
  seconds INTEGER NOT NULL,   -- seconds in the toy, at most 1800
  again INTEGER NOT NULL,     -- 1: the toy was opened on an earlier day too
  feel TEXT,                  -- 'love', 'meh' or NULL
  laggy INTEGER NOT NULL,     -- 1: marked laggy
  platform TEXT NOT NULL,     -- 'ios', 'android' or 'web'
  build TEXT,                 -- the app's build, where the frame knows it
  -- from Dec 28 2026 (migrations/2026-12-28-play.sql; NULL on rows from before): toy-kit's play.rs
  left TEXT,                  -- 'back', 'pinch' or 'away' (the app put away in the toy)
  wait_ms INTEGER,            -- the touch that asked to go in to the toy open
  close_ms INTEGER,           -- the way back to the Earth answering again (Dec 31 2026, migrations/2026-12-31-close.sql)
  screen TEXT,                -- 'small' (a phone) or 'large'
  os TEXT,                    -- the system's major version (iOS 18, Android API 35; none on the web)
  first_touch_ms INTEGER,     -- the toy open to the first real finger (NULL: never touched)
  touches INTEGER,            -- real fingers down
  sheet INTEGER,              -- the sheet (rules, switches) opened
  museum INTEGER,             -- "Where this comes from" opened
  show_me INTEGER,            -- "Show me" pressed
  demo TEXT,                  -- the last demo 'watched' or 'cut' short
  flips INTEGER,              -- switches flipped
  off INTEGER,                -- switches off at the end
  fps INTEGER,                -- frames a second seen
  slow INTEGER,               -- percent of frames over 50 ms
  rounds INTEGER,             -- a game's rounds ended
  best INTEGER,               -- the best score of them (the toy's own scale)
  players INTEGER,            -- the most players in a round
  hosted INTEGER,             -- play by link: games opened for a friend
  joined INTEGER,             --   a friend's game joined
  failed INTEGER,             --   opening or joining failed, or the line lost
  -- from Dec 29 2026 (migrations/2026-12-29-speed.sql)
  gpu_ms INTEGER,             -- the GPU's time for a frame, median, whole ms (where the GPU has timestamps)
  gpu_slow_ms INTEGER,        --   and the 1-in-20 longest
  hot INTEGER,                -- the hottest the phone got: 0 as usual, 1 warm, 2 serious, 3 critical
  tier TEXT                   -- iPhone chip group 'a12-a13' 'a14-a15' 'a16-a17' 'a18+'; Android and the web's
                              --   Chrome: 'low' or memory 'mem-lt4' 'mem-4-8' 'mem-8+'; NULL where unknown
);
CREATE INDEX IF NOT EXISTS visits_toy ON visits (toy);
CREATE TABLE IF NOT EXISTS cards (
  day TEXT NOT NULL,
  toy TEXT NOT NULL,
  how TEXT NOT NULL,          -- 'light' (touched), 'reader' (a screen reader's button), 'link' (#<toy> on the web)
  seconds INTEGER NOT NULL,   -- how long the card was up
  opened INTEGER NOT NULL,    -- 1: the reader went in
  warm_ms INTEGER,            -- the toy's making (NULL: put away before it was ready)
  platform TEXT NOT NULL, build TEXT, os TEXT, tier TEXT
);
CREATE INDEX IF NOT EXISTS cards_toy ON cards (toy);
CREATE TABLE IF NOT EXISTS sessions (
  day TEXT NOT NULL,
  seconds INTEGER NOT NULL,   -- the app in front, launch or return to put away (at most 4 hours)
  cards INTEGER NOT NULL,     -- cards raised
  opened INTEGER NOT NULL,    -- toys opened
  first INTEGER NOT NULL,     -- 1: before the reader's first touch ever (a first launch)
  screen TEXT, touches INTEGER, first_touch_ms INTEGER, fps INTEGER, slow INTEGER,  -- on the Earth itself
  platform TEXT NOT NULL, build TEXT, os TEXT,
  gpu_ms INTEGER, gpu_slow_ms INTEGER, hot INTEGER, tier TEXT  -- as on visits (Dec 29 2026)
);
CREATE TABLE IF NOT EXISTS troubles (
  day TEXT NOT NULL,
  toy TEXT NOT NULL,
  what TEXT NOT NULL,         -- 'gpu', 'gpu-late' (this GPU can't make it), 'error'
  platform TEXT NOT NULL, build TEXT, os TEXT, tier TEXT
);
