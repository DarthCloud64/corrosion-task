// @generated automatically by Diesel CLI.

diesel::table! {
    tasks (id) {
        #[max_length = 255]
        id -> Varchar,
        #[max_length = 255]
        title -> Varchar,
        description -> Nullable<Text>,
        #[max_length = 50]
        status -> Varchar,
        #[max_length = 50]
        priority -> Varchar,
        #[max_length = 255]
        assignee -> Nullable<Varchar>,
        #[max_length = 255]
        creator -> Varchar,
        tags -> Array<Nullable<Text>>,
        created_at -> Int8,
        updated_at -> Int8,
    }
}
