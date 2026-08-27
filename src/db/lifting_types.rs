use serde::Serialize;
use sqlx::{Pool, Postgres, prelude::FromRow};
use uuid::Uuid;

use crate::error::AppResult;

/*
    Functions to pull all table entries required to describe lift types:
        - actual lift types with names, is_weighted, ids
        - hierarchy of categories

*/

pub async fn get_all_lift_type_categories_table(pool: Pool<Postgres>) -> AppResult<Vec<LiftTypeCategoryEntry>> {
    let lift_type_categories: Vec<LiftTypeCategoryEntry> = 
        sqlx::query_as!(
            LiftTypeCategoryEntry,
            "
            SELECT
                lift_type_id,
                lift_category_id
            FROM lift_type_categories;
            "
        )
        .fetch_all(&pool)
        .await
        ?;
    
    Ok(lift_type_categories)
}

pub async fn get_all_lift_category_hierarchy_table(pool: Pool<Postgres>) -> AppResult<Vec<LiftCategoryHierarchyEntry>> {
    let lift_category_hierarchy: Vec<LiftCategoryHierarchyEntry> = 
        sqlx::query_as!(
            LiftCategoryHierarchyEntry,
            "
            SELECT
                ancestor_id, 
                descendant_id
            FROM lift_category_hierarchy;
            "
        )
        .fetch_all(&pool)
        .await
        ?;
    
    Ok(lift_category_hierarchy)
}

pub async fn get_all_lift_categories_table(pool: Pool<Postgres>) -> AppResult<Vec<LiftCategoryEntry>> {
    let lift_categories: Vec<LiftCategoryEntry> = 
        sqlx::query_as!(
            LiftCategoryEntry,
            "
            SELECT
                id, 
                name
            FROM lift_categories;
            "
        )
        .fetch_all(&pool)
        .await
        ?;
    
    Ok(lift_categories)
}

pub async fn get_all_lift_types_table(pool: Pool<Postgres>) -> AppResult<Vec<LiftTypeEntry>> {
    let lift_types: Vec<LiftTypeEntry> = 
        sqlx::query_as!(
            LiftTypeEntry,
            "
            SELECT
                id, 
                name, 
                is_weighted
            FROM lift_types;
            "
        )
        .fetch_all(&pool)
        .await
        ?;
    
    Ok(lift_types)
}

#[derive(Debug, Serialize, FromRow)]
pub struct LiftTypeEntry {
    id: Uuid,
    name: String,
    is_weighted: bool,

    // created_at: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct LiftCategoryEntry {
    id: Uuid,
    name: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct LiftCategoryHierarchyEntry {
    ancestor_id: Uuid,
    descendant_id: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct LiftTypeCategoryEntry {
    lift_type_id: Uuid,
    lift_category_id: String,
}