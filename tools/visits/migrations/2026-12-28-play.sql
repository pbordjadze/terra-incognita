-- Dec 28 2026: how each visit was played (toy-kit's play.rs) and Terra's notes (cards, sessions, troubles).
-- Run once on the live database, before the worker that writes these is deployed.
ALTER TABLE visits ADD COLUMN left TEXT;
ALTER TABLE visits ADD COLUMN wait_ms INTEGER;
ALTER TABLE visits ADD COLUMN screen TEXT;
ALTER TABLE visits ADD COLUMN os TEXT;
ALTER TABLE visits ADD COLUMN first_touch_ms INTEGER;
ALTER TABLE visits ADD COLUMN touches INTEGER;
ALTER TABLE visits ADD COLUMN sheet INTEGER;
ALTER TABLE visits ADD COLUMN museum INTEGER;
ALTER TABLE visits ADD COLUMN show_me INTEGER;
ALTER TABLE visits ADD COLUMN demo TEXT;
ALTER TABLE visits ADD COLUMN flips INTEGER;
ALTER TABLE visits ADD COLUMN off INTEGER;
ALTER TABLE visits ADD COLUMN fps INTEGER;
ALTER TABLE visits ADD COLUMN slow INTEGER;
ALTER TABLE visits ADD COLUMN rounds INTEGER;
ALTER TABLE visits ADD COLUMN best INTEGER;
ALTER TABLE visits ADD COLUMN players INTEGER;
ALTER TABLE visits ADD COLUMN hosted INTEGER;
ALTER TABLE visits ADD COLUMN joined INTEGER;
ALTER TABLE visits ADD COLUMN failed INTEGER;
CREATE TABLE IF NOT EXISTS cards (
  day TEXT NOT NULL,
  toy TEXT NOT NULL,
  how TEXT NOT NULL,          -- 'light' (touched), 'reader' (a screen reader's button), 'link' (#<toy> on the web)
  seconds INTEGER NOT NULL,   -- how long the card was up
  opened INTEGER NOT NULL,    -- 1: the reader went in
  warm_ms INTEGER,            -- the toy's making (NULL: put away before it was ready)
  platform TEXT NOT NULL, build TEXT, os TEXT
);
CREATE INDEX IF NOT EXISTS cards_toy ON cards (toy);
CREATE TABLE IF NOT EXISTS sessions (
  day TEXT NOT NULL,
  seconds INTEGER NOT NULL,   -- the app in front, launch or return to put away (at most 4 hours)
  cards INTEGER NOT NULL,     -- cards raised
  opened INTEGER NOT NULL,    -- toys opened
  first INTEGER NOT NULL,     -- 1: before the reader's first touch ever (a first launch)
  screen TEXT, touches INTEGER, first_touch_ms INTEGER, fps INTEGER, slow INTEGER,  -- on the Earth itself
  platform TEXT NOT NULL, build TEXT, os TEXT
);
CREATE TABLE IF NOT EXISTS troubles (
  day TEXT NOT NULL,
  toy TEXT NOT NULL,
  what TEXT NOT NULL,         -- 'gpu', 'gpu-late' (this GPU can't make it), 'error'
  platform TEXT NOT NULL, build TEXT, os TEXT
);
