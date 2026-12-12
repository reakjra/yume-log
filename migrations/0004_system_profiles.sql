CREATE TABLE system_profiles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    specs TEXT NOT NULL DEFAULT ''
);

INSERT INTO system_profiles (name, specs)
SELECT system_name, system_specs FROM games
WHERE id IN (SELECT max(id) FROM games WHERE system_name != '' GROUP BY system_name);
