-- Removes all the recorded history, which can't be made again.
DROP TRIGGER ticket_stays_chantier_update;
DROP TRIGGER ticket_stays_sprint_update;
DROP TRIGGER ticket_stays_insert;
DROP TRIGGER scope_records_chantier_update;
DROP TRIGGER scope_records_sprint_update;
DROP TRIGGER scope_records_chantier_insert;
DROP TRIGGER scope_records_sprint_insert;
DROP TABLE scope_records;
DROP TABLE ticket_stays;
