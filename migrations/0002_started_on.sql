ALTER TABLE games ADD COLUMN started_on TEXT;

UPDATE games SET finished_on = NULL WHERE status != 'reviewed';
