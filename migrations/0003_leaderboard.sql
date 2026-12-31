CREATE TABLE IF NOT EXISTS leaderboard (
  history_key TEXT PRIMARY KEY NOT NULL,
  display_name TEXT NOT NULL DEFAULT '',
  score INTEGER NOT NULL DEFAULT 0,
  avg_fps REAL NOT NULL DEFAULT 0,
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_leaderboard_fps ON leaderboard (avg_fps DESC, score DESC);
