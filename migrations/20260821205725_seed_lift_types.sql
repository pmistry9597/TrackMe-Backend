INSERT INTO lift_types (id, name, is_weighted) VALUES
    (CAST('01a00c8e7a3b73b28993f1bbde79a058' AS UUID), 'Pull Ups', FALSE),
    (CAST('01a00c8e7a3b73b28993f1c5f98b3666' AS UUID), 'Seated Cable Row', TRUE),
    (CAST('01a00c8e7a3b73b28993f1da396f0e8d' AS UUID), 'Dips', TRUE),
    (CAST('01a00c8e7a3b73b28993f1e9a3aedeb0' AS UUID), 'RDL', TRUE),
    (CAST('01a00c8e7a3b73b28993f1f19d88fab7' AS UUID), 'Standing Calf Raise', TRUE),
    (CAST('01a00c8e7a3b73b28993f209c56bf812' AS UUID), 'Hanging Leg Raise', FALSE)
ON CONFLICT (id) DO NOTHING;