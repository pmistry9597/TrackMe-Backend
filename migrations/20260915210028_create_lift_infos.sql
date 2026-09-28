CREATE TABLE "lift_infos" (
	"id"	UUID NOT NULL,
	"lift_type_id"	UUID,
	"session_id"	UUID,
	"user_id"	UUID NOT NULL, -- Don't forget FK constraint once users are fully added!
    "updated_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	"created_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	FOREIGN KEY("lift_type_id") REFERENCES "lift_types"("id"),
	FOREIGN KEY("session_id") REFERENCES "sessions"("id") ON DELETE CASCADE,
	PRIMARY KEY("id")
);