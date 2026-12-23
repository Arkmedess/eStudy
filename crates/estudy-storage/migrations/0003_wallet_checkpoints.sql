-- Ponto de controle da carteira: último lançamento conhecido de cada perfil.
-- Sem ele, apagar os últimos lançamentos deixaria uma cadeia menor e ainda válida.
CREATE TABLE IF NOT EXISTS wallet_checkpoints (
    profile_id TEXT PRIMARY KEY REFERENCES local_profiles(id) ON DELETE CASCADE,
    seq        INTEGER NOT NULL CHECK (seq >= 1),
    hmac_sig   TEXT NOT NULL
);

-- Carteiras já existentes começam controladas a partir de onde estão.
INSERT OR IGNORE INTO wallet_checkpoints (profile_id, seq, hmac_sig)
SELECT last.profile_id, last.seq, last.hmac_sig
FROM wallet_ledger last
WHERE last.seq = (SELECT MAX(seq) FROM wallet_ledger WHERE profile_id = last.profile_id);
