INSERT INTO lift_categories (id, name) VALUES
    (CAST('00000000-0000-0000-0000-000000000000' AS UUID), 'root'),
    (CAST('01a00c8e-7a3b-73b2-8993-f1684111edbe' AS UUID), 'Lats'),
    (CAST('01a00c8e-7a3b-73b2-8993-f18ae8d166b6' AS UUID), 'Lower Body'),
    (CAST('01a00c8e-7a3b-73b2-8993-f1795752c3e1' AS UUID), 'Chest'),
    (CAST('01a00c8e-7a3b-73b2-8993-f1a6bad0f040' AS UUID), 'Upper Body'),
    (CAST('01a00c8e-7a3b-73b2-8993-f197f2eaed22' AS UUID), 'Core')
ON CONFLICT (id) DO NOTHING;
