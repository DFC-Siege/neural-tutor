UPDATE registration_settings
SET policy = 'closed'
WHERE NOT EXISTS (SELECT FROM users);
