CREATE TABLE games (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('reviewed', 'playing', 'wanted')),
    score INTEGER CHECK (score BETWEEN 1 AND 10),
    hours INTEGER CHECK (hours >= 0),
    finished_on TEXT,
    summary TEXT NOT NULL DEFAULT '',
    review TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    fav INTEGER NOT NULL DEFAULT 0,
    cover TEXT
);

CREATE TABLE screenshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    file TEXT NOT NULL
);

CREATE INDEX screenshots_by_game ON screenshots (game_id);
