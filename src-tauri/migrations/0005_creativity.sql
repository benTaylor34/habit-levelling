-- Add the Creativity stat. SQLite can't change a CHECK constraint in place,
-- so the two tables that list the stats are rebuilt with Creativity added.
--
-- SQLx runs every migration in a transaction, where foreign keys can't be
-- switched off. With them on, dropping `habits` cascades and deletes every
-- habit_completions and luck_rolls row, so those are copied aside first and
-- put back, ids and all, once the new `habits` is in place. It's one
-- transaction: if anything fails, nothing changes.

CREATE TEMP TABLE keep_completions AS SELECT * FROM habit_completions;
CREATE TEMP TABLE keep_luck_rolls AS SELECT * FROM luck_rolls;

CREATE TABLE habits_new (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    name           TEXT    NOT NULL,
    description    TEXT,
    created_at     TEXT    NOT NULL DEFAULT (datetime('now')),
    archived       INTEGER NOT NULL DEFAULT 0,
    primary_stat   TEXT CHECK (primary_stat IN ('strength', 'dexterity', 'constitution', 'intelligence', 'wisdom', 'charisma', 'creativity')),
    secondary_stat TEXT CHECK (secondary_stat IN ('strength', 'dexterity', 'constitution', 'intelligence', 'wisdom', 'charisma', 'creativity'))
);
INSERT INTO habits_new (id, name, description, created_at, archived, primary_stat, secondary_stat)
    SELECT id, name, description, created_at, archived, primary_stat, secondary_stat FROM habits;
DROP TABLE habits; -- cascades: empties habit_completions and luck_rolls
ALTER TABLE habits_new RENAME TO habits;

INSERT INTO habit_completions (id, habit_id, date, minutes, difficulty)
    SELECT id, habit_id, date, minutes, difficulty FROM keep_completions;
INSERT INTO luck_rolls (id, habit_id, date, streak, xp)
    SELECT id, habit_id, date, streak, xp FROM keep_luck_rolls;
DROP TABLE keep_completions;
DROP TABLE keep_luck_rolls;

CREATE TABLE quest_completions_new (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    date     TEXT    NOT NULL,          -- local calendar day, YYYY-MM-DD
    quest_id TEXT    NOT NULL,          -- catalog id, e.g. 'str-pushups'
    stat     TEXT    NOT NULL CHECK (stat IN ('strength', 'dexterity', 'constitution', 'intelligence', 'wisdom', 'charisma', 'creativity')),
    amount   INTEGER NOT NULL,
    xp       INTEGER NOT NULL,
    UNIQUE (date, quest_id)
);
INSERT INTO quest_completions_new (id, date, quest_id, stat, amount, xp)
    SELECT id, date, quest_id, stat, amount, xp FROM quest_completions;
DROP TABLE quest_completions;
ALTER TABLE quest_completions_new RENAME TO quest_completions;
