INSERT INTO lift_type_categories (lift_type_id, lift_category_id) VALUES
    (CAST('01a00c8e-7a3b-73b2-8993-f1bbde79a058' AS UUID), CAST('01a00c8e-7a3b-73b2-8993-f1684111edbe' AS UUID)),
    (CAST('01a00c8e-7a3b-73b2-8993-f1c5f98b3666' AS UUID), CAST('01a00c8e-7a3b-73b2-8993-f1684111edbe' AS UUID)),
    (CAST('01a00c8e-7a3b-73b2-8993-f209c56bf812' AS UUID), CAST('01a00c8e-7a3b-73b2-8993-f197f2eaed22' AS UUID)),
    (CAST('01a00c8e-7a3b-73b2-8993-f1da396f0e8d' AS UUID), CAST('01a00c8e-7a3b-73b2-8993-f1795752c3e1' AS UUID)),
    (CAST('01a00c8e-7a3b-73b2-8993-f1e9a3aedeb0' AS UUID), CAST('01a00c8e-7a3b-73b2-8993-f18ae8d166b6' AS UUID)),
    (CAST('01a00c8e-7a3b-73b2-8993-f1f19d88fab7' AS UUID), CAST('01a00c8e-7a3b-73b2-8993-f18ae8d166b6' AS UUID))
ON CONFLICT (lift_type_id, lift_category_id) DO NOTHING;