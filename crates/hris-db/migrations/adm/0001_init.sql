-- adm: identitas, akses, dan audit (database terpisah).

CREATE TABLE IF NOT EXISTS adm_user (
    id              BIGSERIAL PRIMARY KEY,
    email           TEXT NOT NULL UNIQUE,
    password_hash   TEXT NOT NULL,
    role            TEXT NOT NULL,
    full_name       TEXT NOT NULL,
    employee_id     BIGINT,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_adm_user_employee ON adm_user(employee_id);

CREATE TABLE IF NOT EXISTS adm_audit_log (
    id              BIGSERIAL PRIMARY KEY,
    actor_user_id   BIGINT,
    actor_name      TEXT NOT NULL,
    action          TEXT NOT NULL,
    entity          TEXT NOT NULL,
    entity_id       BIGINT,
    detail          TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_audit_created ON adm_audit_log(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_entity ON adm_audit_log(entity, entity_id);
