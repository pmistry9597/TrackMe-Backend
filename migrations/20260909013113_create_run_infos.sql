CREATE TABLE "run_infos" (
	"id"	UUID NOT NULL,
	"distance"	DOUBLE PRECISION,

	"user_id"	UUID NOT NULL, -- Don't forget FK constraint once users are fully added!

    "updated_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL,
	"created_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	PRIMARY KEY("id")
);