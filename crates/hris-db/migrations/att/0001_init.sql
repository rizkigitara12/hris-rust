-- att: kehadiran harian (database terpisah).
-- employee_id merujuk ke database emp.

CREATE TABLE IF NOT EXISTS att_attendance (
    id          BIGSERIAL PRIMARY KEY,
    employee_id BIGINT NOT NULL,
    work_date   TEXT NOT NULL,
    clock_in    TEXT,
    clock_out   TEXT,
    status      TEXT NOT NULL DEFAULT 'present',
    source      TEXT NOT NULL DEFAULT 'web',
    note        TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    UNIQUE (employee_id, work_date)
);

CREATE INDEX IF NOT EXISTS idx_att_date ON att_attendance(work_date);
CREATE INDEX IF NOT EXISTS idx_att_employee ON att_attendance(employee_id);
