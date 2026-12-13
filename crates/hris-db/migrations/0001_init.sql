-- 0001_init.sql — skema inti fase F0–F3 (SQLite untuk lingkungan demo lokal).
-- Nama tabel mengikuti konvensi PRD: tbl_ (master), adm_ (akses), emp_, att_.

CREATE TABLE tbl_department (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    code        TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    is_dummy    INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE tbl_position (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    code            TEXT NOT NULL UNIQUE,
    name            TEXT NOT NULL,
    department_id   INTEGER REFERENCES tbl_department(id),
    is_dummy        INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE adm_user (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    email           TEXT NOT NULL UNIQUE,
    password_hash   TEXT NOT NULL,
    role            TEXT NOT NULL,
    full_name       TEXT NOT NULL,
    employee_id     INTEGER REFERENCES emp_employee(id),
    is_active       INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL
);

CREATE TABLE emp_employee (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    employee_no     TEXT NOT NULL UNIQUE,
    full_name       TEXT NOT NULL,
    email           TEXT NOT NULL UNIQUE,
    phone           TEXT NOT NULL DEFAULT '',
    department_id   INTEGER REFERENCES tbl_department(id),
    position_id     INTEGER REFERENCES tbl_position(id),
    supervisor_id   INTEGER REFERENCES emp_employee(id),
    join_date       TEXT NOT NULL,
    employment_type TEXT NOT NULL DEFAULT 'permanent',
    status          TEXT NOT NULL DEFAULT 'active',
    is_dummy        INTEGER NOT NULL DEFAULT 1,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    deleted_at      TEXT
);

CREATE INDEX idx_emp_department ON emp_employee(department_id);
CREATE INDEX idx_emp_supervisor ON emp_employee(supervisor_id);
CREATE INDEX idx_emp_status ON emp_employee(status);

CREATE TABLE att_attendance (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    employee_id INTEGER NOT NULL REFERENCES emp_employee(id),
    work_date   TEXT NOT NULL,
    clock_in    TEXT,
    clock_out   TEXT,
    status      TEXT NOT NULL DEFAULT 'present',
    source      TEXT NOT NULL DEFAULT 'web',
    note        TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    UNIQUE (employee_id, work_date)
);

CREATE INDEX idx_att_date ON att_attendance(work_date);

CREATE TABLE att_leave_type (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    code            TEXT NOT NULL UNIQUE,
    name_id         TEXT NOT NULL,
    name_en         TEXT NOT NULL,
    annual_quota    INTEGER NOT NULL DEFAULT 0,
    is_dummy        INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE att_leave_balance (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    employee_id     INTEGER NOT NULL REFERENCES emp_employee(id),
    leave_type_id   INTEGER NOT NULL REFERENCES att_leave_type(id),
    year            INTEGER NOT NULL,
    entitled        INTEGER NOT NULL DEFAULT 0,
    used            INTEGER NOT NULL DEFAULT 0,
    UNIQUE (employee_id, leave_type_id, year)
);

CREATE TABLE att_leave_request (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    employee_id     INTEGER NOT NULL REFERENCES emp_employee(id),
    leave_type_id   INTEGER NOT NULL REFERENCES att_leave_type(id),
    start_date      TEXT NOT NULL,
    end_date        TEXT NOT NULL,
    days            INTEGER NOT NULL,
    reason          TEXT NOT NULL,
    status          TEXT NOT NULL DEFAULT 'pending',
    approver_id     INTEGER REFERENCES emp_employee(id),
    decided_at      TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE INDEX idx_leave_employee ON att_leave_request(employee_id, status);
CREATE INDEX idx_leave_status ON att_leave_request(status);

CREATE TABLE adm_audit_log (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    actor_user_id   INTEGER REFERENCES adm_user(id),
    actor_name      TEXT NOT NULL,
    action          TEXT NOT NULL,
    entity          TEXT NOT NULL,
    entity_id       INTEGER,
    detail          TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL
);

CREATE INDEX idx_audit_created ON adm_audit_log(created_at DESC);
