-- Perbaiki spasi ganda pada full_name generated column.

ALTER TABLE alr46_emp.employees DROP COLUMN full_name;
ALTER TABLE alr46_emp.employees ADD COLUMN full_name TEXT GENERATED ALWAYS AS (
    btrim(first_name || ' ' || COALESCE(mid_name || ' ', '') || COALESCE(last_name, ''))
) STORED;
