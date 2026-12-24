-- Finanças: valores em centavos inteiros e positivos; o sentido vem da categoria.
CREATE TABLE finance_entries (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    cents INTEGER NOT NULL CHECK (cents > 0),
    category TEXT NOT NULL,
    place TEXT NOT NULL,
    day TEXT NOT NULL,
    group_id TEXT,
    part INTEGER,
    parts INTEGER,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_finance_entries_day ON finance_entries (day);

CREATE TABLE finance_plans (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    cents INTEGER NOT NULL CHECK (cents > 0),
    category TEXT NOT NULL,
    place TEXT NOT NULL,
    since TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE finance_goals (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    target INTEGER NOT NULL CHECK (target > 0),
    monthly INTEGER NOT NULL,
    updated_at TEXT NOT NULL
);

-- `limit.<categoria>`, `start.<lugar>` e `card_day`.
CREATE TABLE finance_settings (
    key TEXT PRIMARY KEY,
    value INTEGER NOT NULL
);
