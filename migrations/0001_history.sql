CREATE TABLE IF NOT EXISTS devices (
  history_key TEXT PRIMARY KEY NOT NULL,
  display_name TEXT NOT NULL DEFAULT '',
  latest_score INTEGER NOT NULL DEFAULT 0,
  latest_grade TEXT NOT NULL DEFAULT '',
  scan_count INTEGER NOT NULL DEFAULT 0,
  last_seen TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS scans (
  id TEXT PRIMARY KEY NOT NULL,
  history_key TEXT NOT NULL,
  scanned_at TEXT NOT NULL,
  health_score INTEGER NOT NULL,
  health_grade TEXT NOT NULL,
  kind TEXT NOT NULL DEFAULT 'scan',
  payload_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_scans_history_time ON scans (history_key, scanned_at DESC);

CREATE TABLE IF NOT EXISTS rate_limits (
  bucket TEXT PRIMARY KEY NOT NULL,
  window_start INTEGER NOT NULL,
  count INTEGER NOT NULL
);
