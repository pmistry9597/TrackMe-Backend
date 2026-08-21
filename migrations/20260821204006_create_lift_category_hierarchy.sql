CREATE TABLE "lift_category_hierarchy" (
	"ancestor_id"	UUID,
	"descendant_id"	UUID,
	"created_at"	TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
	FOREIGN KEY("descendant_id") REFERENCES "lift_categories"("id") ON DELETE CASCADE,
	FOREIGN KEY("ancestor_id") REFERENCES "lift_categories"("id") ON DELETE CASCADE,
	PRIMARY KEY("ancestor_id","descendant_id")
);