CREATE TABLE "lift_sets" (
	"reps"	INTEGER NOT NULL,
	"weight"	INTEGER,
	"lift_info_id"	UUID,
	"order_idx"	INTEGER NOT NULL,
    "updated_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	"created_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	FOREIGN KEY("lift_info_id") REFERENCES "lift_infos"("id") ON DELETE CASCADE,
	PRIMARY KEY("lift_info_id","order_idx")
);