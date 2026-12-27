CREATE TYPE language AS ENUM ('en', 'nl', 'de', 'fr', 'es');

ALTER TABLE users ADD COLUMN language language;
