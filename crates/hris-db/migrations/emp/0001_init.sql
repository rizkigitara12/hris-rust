-- emp: data induk karyawan (database terpisah).
-- department_id/position_id merujuk ke database org (tanpa FK lintas database).

CREATE TABLE IF NOT EXISTS emp_employee (
    id              BIGSERIAL PRIMARY KEY,
    employee_no     TEXT NOT NULL UNIQUE,
    full_name       TEXT NOT NULL,
    email           TEXT NOT NULL UNIQUE,
    phone           TEXT NOT NULL DEFAULT '',
    department_id   BIGINT,
    position_id     BIGINT,
    supervisor_id   BIGINT REFERENCES emp_employee(id),
    join_date       TEXT NOT NULL,
    employment_type TEXT NOT NULL DEFAULT 'permanent',
    status          TEXT NOT NULL DEFAULT 'active',
    is_dummy        BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    deleted_at      TEXT
);

CREATE INDEX IF NOT EXISTS idx_emp_department ON emp_employee(department_id);
CREATE INDEX IF NOT EXISTS idx_emp_supervisor ON emp_employee(supervisor_id);
CREATE INDEX IF NOT EXISTS idx_emp_status ON emp_employee(status);
