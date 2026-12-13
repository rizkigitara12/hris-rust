-- lve: cuti, saldo, dan pengajuan (database terpisah).
-- employee_id/approver_id merujuk ke database emp.

CREATE TABLE IF NOT EXISTS att_leave_type (
    id              BIGSERIAL PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE,
    name_id         TEXT NOT NULL,
    name_en         TEXT NOT NULL,
    annual_quota    INTEGER NOT NULL DEFAULT 0,
    is_dummy        BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS att_leave_balance (
    id              BIGSERIAL PRIMARY KEY,
    employee_id     BIGINT NOT NULL,
    leave_type_id   BIGINT NOT NULL REFERENCES att_leave_type(id),
    year            INTEGER NOT NULL,
    entitled        INTEGER NOT NULL DEFAULT 0,
    used            INTEGER NOT NULL DEFAULT 0,
    UNIQUE (employee_id, leave_type_id, year)
);

CREATE TABLE IF NOT EXISTS att_leave_request (
    id              BIGSERIAL PRIMARY KEY,
    employee_id     BIGINT NOT NULL,
    leave_type_id   BIGINT NOT NULL REFERENCES att_leave_type(id),
    start_date      TEXT NOT NULL,
    end_date        TEXT NOT NULL,
    days            INTEGER NOT NULL,
    reason          TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending',
    approver_id     BIGINT,
    decided_at      TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_leave_employee ON att_leave_request(employee_id, status);
CREATE INDEX IF NOT EXISTS idx_leave_status ON att_leave_request(status);
