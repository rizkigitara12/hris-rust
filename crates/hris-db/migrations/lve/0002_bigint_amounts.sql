-- Samakan tipe angka cuti dengan model Rust i64 (BIGINT).

ALTER TABLE att_leave_type ALTER COLUMN annual_quota TYPE BIGINT;
ALTER TABLE att_leave_balance ALTER COLUMN year TYPE BIGINT;
ALTER TABLE att_leave_balance ALTER COLUMN entitled TYPE BIGINT;
ALTER TABLE att_leave_balance ALTER COLUMN used TYPE BIGINT;
ALTER TABLE att_leave_request ALTER COLUMN days TYPE BIGINT;
