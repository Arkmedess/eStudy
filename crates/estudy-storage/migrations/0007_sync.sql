-- Sincronização: quando e em qual aparelho cada linha mudou pela última vez. As tabelas da
-- pessoa não mudam; a comparação é pelo resumo do conteúdo.
CREATE TABLE sync_rows (
    tbl    TEXT NOT NULL,
    pk     TEXT NOT NULL,
    hash   TEXT NOT NULL,
    stamp  INTEGER NOT NULL,
    device TEXT NOT NULL,
    gone   INTEGER NOT NULL DEFAULT 0 CHECK (gone IN (0, 1)),
    PRIMARY KEY (tbl, pk)
) WITHOUT ROWID;

-- Lançamentos de moedas de todos os aparelhos. A carteira é assinada em ordem e refeita daqui.
CREATE TABLE sync_ledger (
    idempotency_key TEXT PRIMARY KEY,
    payload_json    TEXT NOT NULL
) WITHOUT ROWID;
