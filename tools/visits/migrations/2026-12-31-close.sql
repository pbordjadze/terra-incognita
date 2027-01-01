-- Dec 31 2026: how long the way back out of a toy took (toy-kit chrome.rs Visit::close_ms).
ALTER TABLE visits ADD COLUMN close_ms INTEGER;
