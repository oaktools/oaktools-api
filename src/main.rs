use axum::{extract::{Path, Request}, middleware::{self, Next}, response::{Response, IntoResponse}, http::StatusCode, routing::{get, post, patch}, Router, Json};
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
    rap: i64,
}

#[derive(Debug, Deserialize)]
struct CreateItem {
    name: String,
    price: i64,
}

#[derive(Deserialize)]
struct UpdateItem {
    name: Option<String>,
    price: Option<i64>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    if std::path::Path::new(".env").exists() {
        dotenvy::dotenv().ok(); 
    }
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
        "CREATE TABLE IF NOT EXISTS prices (
                id      INTEGER PRIMARY KEY AUTOINCREMENT,
                item_id INTEGER NOT NULL,
                price   INTEGER NOT NULL
        ) STRICT",
        (),
    )?;
    conn.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS name ON items(name);",
        (),
    )?;
    let prot_app = Router::new()
        .route("/v1/items", post(create_item))
        .route("/v1/items/{id}", patch(upd_item).delete(del_item))
        .route_layer(middleware::from_fn(auth));
    let app = Router::new()
        .route("/", get(root))
        .route("/v1/items", get(list_items))
        .route("/v1/items/{id}", get(list_item))
        .merge(prot_app);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:17517").await.unwrap();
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
    let item = conn
        .query_row("SELECT * FROM items WHERE id = ?1",
                    (id,),
                    |row| {
                        Ok(Item {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            rap: row.get(2)?,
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
    let created_item_id: Option<i64> = conn
        .query_row(
            "INSERT INTO items (name, rap)
            VALUES (?1, ?2)
            ON CONFLICT(name) DO NOTHING
            RETURNING id",
            params![item.name, item.price],
            |row| row.get(0),
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    conn
        .execute(
            "INSERT INTO prices (item_id, price)
            VALUES (?1, ?2)",
            params![created_item_id, item.price],
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    println!("Created item\nName: {}\nPrice: {}", item.name, item.price);
    Ok(StatusCode::CREATED)
}

async fn upd_item(Path(id): Path<u32>, Json(payload): Json<UpdateItem>) -> Result<StatusCode, StatusCode> {
    if payload.name.is_none() && payload.price.is_none() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let conn = Connection::open("db.db3")
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let updated_item = UpdateItem {
        name: payload.name,
        price: payload.price,
    };
    conn
        .execute(
            "INSERT INTO PRICES (item_id, price)
            VALUES (?1, ?2)",
            params![id, updated_item.price],
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    conn
        .execute(
            "UPDATE items
            SET name = COALESCE(?1, name)
            WHERE id = ?2",
            params![updated_item.name, id]
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let rap: Option<f64> = conn
        .query_row(
            "SELECT AVG(price) FROM prices WHERE item_id = ?1",
            params![id],
            |row| row.get::<_, Option<f64>>(0),
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .map(|value| value.ceil());
    conn
        .execute(
            "UPDATE items
            SET rap = ?1
            WHERE id = ?2",
            params![rap, id],
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(StatusCode::CREATED)
}

async fn del_item(Path(id): Path<u32>) -> Result<StatusCode, StatusCode> {
    let conn = Connection::open("db.db3")
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    conn
        .execute(
            "DELETE FROM items
            WHERE id = ?1",
            params![id],
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    conn
        .execute(
            "DELETE FROM prices
            WHERE item_id = ?1",
            params![id],
        )
        .map_err(|err| {
            eprintln!("Internal server error: {err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(StatusCode::NO_CONTENT)
}

async fn auth(request: Request, next: Next) -> Response {
    let api_key = std::env::var("API_KEY")
        .expect("API key not found!");
    let Some(header) = request.headers().get("Authorization") else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let header = header.to_str();
    if header.unwrap() == api_key {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}
