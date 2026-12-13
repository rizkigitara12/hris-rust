-- Alfa HRIS — struktur fisik sesuai 03b-struktur-database.md
-- Satu database alr46_hris, banyak schema alr46_*.

CREATE SCHEMA IF NOT EXISTS alr46_tbl;
CREATE SCHEMA IF NOT EXISTS alr46_org;
CREATE SCHEMA IF NOT EXISTS alr46_emp;
CREATE SCHEMA IF NOT EXISTS alr46_adm;
CREATE SCHEMA IF NOT EXISTS alr46_att;

-- ---------- alr46_tbl : master ----------
CREATE TABLE IF NOT EXISTS alr46_tbl.leave_types (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE,
    name_id         TEXT NOT NULL,
    name_en         TEXT NOT NULL,
    annual_quota    INTEGER NOT NULL DEFAULT 0,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- ---------- alr46_org : organisasi ----------
CREATE TABLE IF NOT EXISTS alr46_org.departments (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE,
    name_id         TEXT NOT NULL,
    name_en         TEXT NOT NULL,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS alr46_org.positions (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE,
    title_id        TEXT NOT NULL,
    title_en        TEXT NOT NULL,
    department_id   BIGINT REFERENCES alr46_org.departments(id),
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- ---------- alr46_emp : karyawan ----------
CREATE TABLE IF NOT EXISTS alr46_emp.employees (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    empid           TEXT NOT NULL UNIQUE,
    first_name      TEXT NOT NULL,
    mid_name        TEXT,
    last_name       TEXT,
    full_name       TEXT GENERATED ALWAYS AS (
        btrim(first_name || ' ' || COALESCE(mid_name, '') || ' ' || COALESCE(last_name, ''))
    ) STORED,
    email           TEXT NOT NULL UNIQUE,
    phone           TEXT NOT NULL DEFAULT '',
    department_id   BIGINT REFERENCES alr46_org.departments(id),
    position_id     BIGINT REFERENCES alr46_org.positions(id),
    supervisor_id   BIGINT REFERENCES alr46_emp.employees(id),
    join_date       DATE NOT NULL,
    employment_type TEXT NOT NULL DEFAULT 'permanent',
    status          TEXT NOT NULL DEFAULT 'active',
    is_dummy        BOOLEAN NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at      TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_emp_department ON alr46_emp.employees(department_id);
CREATE INDEX IF NOT EXISTS idx_emp_supervisor ON alr46_emp.employees(supervisor_id);
CREATE INDEX IF NOT EXISTS idx_emp_status ON alr46_emp.employees(status);

-- ---------- alr46_adm : akses & audit ----------
CREATE TABLE IF NOT EXISTS alr46_adm.users (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    employee_id     BIGINT REFERENCES alr46_emp.employees(id),
    email           TEXT NOT NULL UNIQUE,
    password_hash   TEXT NOT NULL,
    full_name       TEXT NOT NULL,
    role            TEXT NOT NULL,
    must_change_password BOOLEAN NOT NULL DEFAULT FALSE,
    is_active       BOOLEAN NOT NULL DEFAULT TRUE,
    last_login_at   TIMESTAMPTZ,
    failed_attempts INTEGER NOT NULL DEFAULT 0,
    locale          TEXT NOT NULL DEFAULT 'id',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS alr46_adm.audit_log (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    schema_name     TEXT NOT NULL DEFAULT '',
    table_name      TEXT NOT NULL,
    row_id          BIGINT,
    action          TEXT NOT NULL,
    before          JSONB,
    after           JSONB,
    user_id         BIGINT,
    actor_name      TEXT NOT NULL,
    detail          TEXT NOT NULL DEFAULT '',
    ip              TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_audit_created ON alr46_adm.audit_log(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_row ON alr46_adm.audit_log(table_name, row_id);

-- ---------- alr46_att : kehadiran & cuti ----------
CREATE TABLE IF NOT EXISTS alr46_att.daily_attendance (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    employee_id     BIGINT NOT NULL REFERENCES alr46_emp.employees(id),
    empid           TEXT NOT NULL,
    work_date       DATE NOT NULL,
    time_in         TIME,
    time_out        TIME,
    late_minutes    INTEGER NOT NULL DEFAULT 0,
    status          TEXT NOT NULL DEFAULT 'present',
    source          TEXT NOT NULL DEFAULT 'web',
    note            TEXT NOT NULL DEFAULT '',
    calc_version    INTEGER NOT NULL DEFAULT 1,
    calculated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (employee_id, work_date)
);

CREATE INDEX IF NOT EXISTS idx_att_date ON alr46_att.daily_attendance(work_date);
CREATE INDEX IF NOT EXISTS idx_att_employee ON alr46_att.daily_attendance(employee_id);

CREATE TABLE IF NOT EXISTS alr46_att.leave_balances (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    employee_id     BIGINT NOT NULL REFERENCES alr46_emp.employees(id),
    empid           TEXT NOT NULL,
    leave_type_id   BIGINT NOT NULL REFERENCES alr46_tbl.leave_types(id),
    year            INTEGER NOT NULL,
    entitlement     NUMERIC(6,2) NOT NULL DEFAULT 0,
    used            NUMERIC(6,2) NOT NULL DEFAULT 0,
    pending         NUMERIC(6,2) NOT NULL DEFAULT 0,
    expired_at      DATE,
    UNIQUE (employee_id, leave_type_id, year)
);

CREATE SEQUENCE IF NOT EXISTS alr46_att.leave_request_no_seq;

CREATE TABLE IF NOT EXISTS alr46_att.leave_requests (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    request_no      TEXT NOT NULL UNIQUE DEFAULT ('LV-' || lpad(nextval('alr46_att.leave_request_no_seq')::text, 6, '0')),
    employee_id     BIGINT NOT NULL REFERENCES alr46_emp.employees(id),
    empid           TEXT NOT NULL,
    leave_type_id   BIGINT NOT NULL REFERENCES alr46_tbl.leave_types(id),
    start_date      DATE NOT NULL,
    end_date        DATE NOT NULL,
    days            NUMERIC(6,2) NOT NULL,
    reason          TEXT NOT NULL,
    attachment_path TEXT,
    status          TEXT NOT NULL DEFAULT 'pending',
    approver_id     BIGINT REFERENCES alr46_emp.employees(id),
    approved_at     TIMESTAMPTZ,
    reject_reason   TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_leave_employee ON alr46_att.leave_requests(employee_id, status);
CREATE INDEX IF NOT EXISTS idx_leave_status ON alr46_att.leave_requests(status);

CREATE TABLE IF NOT EXISTS alr46_att.leave_history (
    id              BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    employee_id     BIGINT NOT NULL REFERENCES alr46_emp.employees(id),
    leave_type_id   BIGINT NOT NULL REFERENCES alr46_tbl.leave_types(id),
    request_id      BIGINT REFERENCES alr46_att.leave_requests(id),
    awal            NUMERIC(6,2) NOT NULL DEFAULT 0,
    akhir           NUMERIC(6,2) NOT NULL DEFAULT 0,
    delta           NUMERIC(6,2) NOT NULL DEFAULT 0,
    ket             TEXT NOT NULL DEFAULT '',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_by      BIGINT
);

CREATE INDEX IF NOT EXISTS idx_leave_history_employee ON alr46_att.leave_history(employee_id);
