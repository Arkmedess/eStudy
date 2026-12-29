-- Contas que caem em mais de um dia e valores combinados para um mês só.
CREATE TABLE finance_plan_parts (
    plan_id TEXT NOT NULL,
    seq INTEGER NOT NULL,
    day INTEGER NOT NULL CHECK (day BETWEEN 1 AND 31),
    percent INTEGER NOT NULL CHECK (percent BETWEEN 1 AND 100),
    PRIMARY KEY (plan_id, seq)
);

CREATE TABLE finance_plan_months (
    plan_id TEXT NOT NULL,
    month TEXT NOT NULL,
    cents INTEGER NOT NULL CHECK (cents >= 0),
    PRIMARY KEY (plan_id, month)
);

ALTER TABLE finance_entries ADD COLUMN due_month TEXT;
ALTER TABLE finance_entries ADD COLUMN slice INTEGER;

-- Até aqui, qualquer lançamento da conta quitava o mês dele e o último valor era o esperado.
UPDATE finance_entries SET due_month = substr(day, 1, 7) || '-01', slice = 1
WHERE group_id IN (SELECT id FROM finance_plans);
UPDATE finance_plans SET cents = COALESCE(
    (SELECT e.cents FROM finance_entries e
     WHERE e.group_id = finance_plans.id ORDER BY e.day DESC, e.id DESC LIMIT 1),
    cents);
