-- Contas e temas de gasto criados pela pessoa. As três contas de sempre só aparecem aqui
-- quando alguém muda o nome ou o dia da fatura.
CREATE TABLE finance_accounts (
    key TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    card_day INTEGER NOT NULL CHECK (card_day BETWEEN 1 AND 31)
);

CREATE TABLE finance_themes (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    icon TEXT NOT NULL,
    color INTEGER NOT NULL
);

-- Quem recebe: a poupança da meta, o cartão da fatura, a outra ponta de uma transferência.
ALTER TABLE finance_entries ADD COLUMN to_place TEXT;

INSERT INTO finance_accounts (key, name, kind, card_day)
SELECT 'card', 'Cartão', 'card', value FROM finance_settings
WHERE key = 'card_day' AND value BETWEEN 1 AND 31;
DELETE FROM finance_settings WHERE key = 'card_day';
