-- Terra's visits (tools/visits/worker.js): one row a time in a toy. Day only, no time of day, no id.
CREATE TABLE IF NOT EXISTS visits (
  day TEXT NOT NULL,          -- UTC date the visit arrived
  toy TEXT NOT NULL,          -- toy id (toys/terra/src/doors.rs)
  seconds INTEGER NOT NULL,   -- seconds in the toy, at most 1800
  again INTEGER NOT NULL,     -- 1: the toy was opened on an earlier day too
  feel TEXT,                  -- 'love', 'meh' or NULL
  laggy INTEGER NOT NULL,     -- 1: marked laggy
  platform TEXT NOT NULL,     -- 'ios', 'android' or 'web'
  build TEXT                  -- the app's build, where the frame knows it
);
CREATE INDEX IF NOT EXISTS visits_toy ON visits (toy);
