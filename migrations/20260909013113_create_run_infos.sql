CREATE TABLE "run_infos" (
	"id"	UUID NOT NULL,
	"distance"	DOUBLE PRECISION,

	"user_id"	UUID NOT NULL,

    "updated_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	"created_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	PRIMARY KEY("id"),
	FOREIGN KEY("user_id") REFERENCES "user_auth"("id") ON DELETE CASCADE
);

CREATE INDEX run_infos_user_id_idx ON run_infos (user_id);