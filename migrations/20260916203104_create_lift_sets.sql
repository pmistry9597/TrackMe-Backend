CREATE TABLE "lift_sets" (
	"id"	UUID PRIMARY KEY NOT NULL,
	"reps"	INTEGER NOT NULL,
	"weight"	INTEGER,
	"lift_info_id"	UUID,
	"order_idx"	INTEGER NOT NULL,
	"user_id"	UUID NOT NULL, -- Don't forget FK constraint once users are fully added!
    "updated_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	"created_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	FOREIGN KEY("lift_info_id") REFERENCES "lift_infos"("id") ON DELETE CASCADE
);