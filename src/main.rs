use axum::{extract::{Path, Query}, http::StatusCode, routing::get, Router, Json};
use std::error::Error;
use serde::{Deserialize, Serialize};
use rusqlite::{Connection, params};

#[derive(Debug, Serialize, Clone)]
struct ListedItem {
    id: u32,
    name: String,
}

#[derive(Debug, Serialize, Clone)]
struct Item {
    id: u32,
    name: String,
    price: i64,
}

#[derive(Debug, Deserialize)]
struct CreateItem {
    name: String,
    price: i64,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let conn = Connection::open("db.db3")?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS items (
                id    INTEGER PRIMARY KEY,
                name  TEXT NOT NULL,
                rap   INTEGER NOT NULL
        ) STRICT",
        (),
    )?;
    conn.execute(
        "INSERT INTO items (name, rap)
        SELECT 'dummyItem', 1
        WHERE NOT EXISTS (
            SELECT 1
            FROM items
            WHERE name = 'dummyItem'
        );",
            (),
    )?;
    conn.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS name ON items(name);",
        (),
    )?;
    let app = Router::new()
        .route("/", get(root))
        .route("/v1/items", get(list_items).post(create_item).patch(upd_item))
        .route("/v1/items/{id}", get(list_item));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    Ok(())
}

async fn root() -> &'static str {
    "OakTools API\nProudly coded in Rust\nhttps://oaktools.github.io"
}

async fn list_items() -> Result<Json<Vec<ListedItem>>, StatusCode> {
    let conn = Connection::open("db.db3")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut items_stmt = conn
        .prepare("SELECT * FROM items")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let items_iter = items_stmt.query_map([], |row| Ok(ListedItem {
        id: row.get(0)?,
        name: row.get(1)?,
    }))
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let items = items_iter
        .collect::<Result<Vec<ListedItem>, rusqlite::Error>>()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(items))
}

async fn list_item(Path(id): Path<u32>) -> Result<Json<Item>, StatusCode> {
    let conn = Connection::open("db.db3")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut item = conn
        .query_row("SELECT * FROM items WHERE id = ?1",
                    (id,),
                    |row| {
                        Ok(Item {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            price: row.get(2)?,
                        })
                    })
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(item))
}

async fn create_item(Json(payload): Json<CreateItem>) -> Result<StatusCode, StatusCode> {
    let conn = Connection::open("db.db3")
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let item = CreateItem {
        name: payload.name,
        price: payload.price,
    };
    let create_item_stmt = conn
        .execute(
            "INSERT INTO items (name, rap)
            VALUES (?1, ?2)
            ON CONFLICT(name) DO NOTHING",
            params![item.name, item.price],
    )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    println!("Created item\nName: {}\nPrice: {}", item.name, item.price);
    Ok(StatusCode::CREATED)
}

async fn upd_item(Json(payload): Json<CreateItem>) -> Result<StatusCode, StatusCode> {
    Ok(StatusCode::NOT_IMPLEMENTED)
}