-- Dec 29 2026: the GPU's time for a frame, the phone's heat and its generation (toy-kit play.rs, the frames'
-- `tier`). Run once on the live database, before the worker that writes these is deployed.
ALTER TABLE visits ADD COLUMN gpu_ms INTEGER;
ALTER TABLE visits ADD COLUMN gpu_slow_ms INTEGER;
ALTER TABLE visits ADD COLUMN hot INTEGER;
ALTER TABLE visits ADD COLUMN tier TEXT;
ALTER TABLE sessions ADD COLUMN gpu_ms INTEGER;
ALTER TABLE sessions ADD COLUMN gpu_slow_ms INTEGER;
ALTER TABLE sessions ADD COLUMN hot INTEGER;
ALTER TABLE sessions ADD COLUMN tier TEXT;
ALTER TABLE cards ADD COLUMN tier TEXT;
ALTER TABLE troubles ADD COLUMN tier TEXT;
