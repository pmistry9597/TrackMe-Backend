CREATE TABLE "sessions" (
	"id"	UUID NOT NULL,
	"notes"	TEXT NOT NULL,
	"start"	TIMESTAMP WITH TIME ZONE,
	"end"	TIMESTAMP WITH TIME ZONE,
	"run_info_id"	UUID,
	"is_lift"	BOOLEAN NOT NULL DEFAULT FALSE,
	"user_id"	UUID NOT NULL,

    "updated_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	"created_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	FOREIGN KEY("run_info_id") REFERENCES "run_infos"("id") ON DELETE CASCADE,
	PRIMARY KEY("id"),
	CONSTRAINT "mutex_run_or_lift" CHECK(("run_info_id" IS NOT NULL AND "is_lift" IS FALSE) OR ("run_info_id" IS NULL AND "is_lift" IS TRUE)),
	FOREIGN KEY("user_id") REFERENCES "user_auth"("id") ON DELETE CASCADE
);

CREATE INDEX sessions_user_id_idx ON sessions (user_id);