use crate::db::{parser::Parser, schema::Row, storage_engine::FileSystem};

mod db;

fn main() {
    println!("Hello, world!");

    let mut filesystem = FileSystem::new("database.db");
    filesystem.insert_row(
        "users",
        Row {
            data: vec![
                ("id".to_string(), "1".to_string()),
                ("name".to_string(), "remmy omeje".to_string()),
                ("email".to_string(), "remmy.ro@gmail.com".to_string()),
            ]
            .into_iter()
            .collect(),
        },
    );

    let input = "SELECT * FROM users";
}
