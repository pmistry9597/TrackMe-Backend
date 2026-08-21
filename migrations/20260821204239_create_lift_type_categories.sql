CREATE TABLE "lift_type_categories" (
	"lift_type_id"	UUID,
	"lift_category_id"	UUID,
	FOREIGN KEY("lift_type_id") REFERENCES "lift_types"("id") ON DELETE CASCADE,
	FOREIGN KEY("lift_category_id") REFERENCES "lift_categories"("id") ON DELETE CASCADE,
	PRIMARY KEY("lift_type_id","lift_category_id")
);