use actix_web::{get, web, App, HttpServer, HttpResponse, Responder};
use serde::Serialize;
use sqlx::mysql::MySqlPoolOptions;
use sqlx::{MySqlPool, Row};
use std::fs;

// 検索結果を格納する構造体（JSONやテンプレート用）
#[derive(Serialize)]
struct ZipRow {
    zipcode: String,
    prefecture: String,
    city: String,
    town: String,
}

// メインのハンドラー
#[get("/")]
async fn index(
    pool: web::Data<MySqlPool>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let q_zip = query.get("q").cloned().unwrap_or_default();
    let q_addr = query.get("addr").cloned().unwrap_or_default();

    let mut rows_html = String::new();

    if !q_zip.is_empty() || !q_addr.is_empty() {
        // SQLの構築
        let sql = if !q_zip.is_empty() {
            "SELECT zipcode, prefectures, city, town FROM zipcode WHERE zipcode LIKE ? LIMIT 100"
        } else {
            "SELECT zipcode, prefectures, city, town FROM zipcode WHERE CONCAT(prefectures, city, town) LIKE ? LIMIT 100"
        };

        let param = if !q_zip.is_empty() { format!("{}%", q_zip) } else { format!("%{}%", q_addr) };

        // DBクエリ実行
        let results = sqlx::query(sql)
            .bind(param)
            .fetch_all(pool.get_ref())
            .await;

        if let Ok(records) = results {
            for row in records {
                let z: String = row.get(0);
                let p: String = row.get(1);
                let c: String = row.get(2);
                let t: String = row.get(3);
                
                let full_addr = format!("{}{}{}", p, c, t);
                let zip_fmt = if z.len() >= 7 { format!("〒{}-{}", &z[0..3], &z[3..7]) } else { format!("〒{}", z) };

                rows_html.push_str(&format!(
                    "<tr>
                        <td><span style='font-family:monospace; font-weight:bold; color:#f74c00;'>{}</span></td>
                        <td>{}</td>
                        <td align='right'>
                            <button class='action-btn maps-btn' onclick=\"openMap('{}')\">MAP</button>
                            <button class='action-btn ai-btn' onclick=\"openAI('{}')\">AI</button>
                        </td>
                    </tr>",
                    zip_fmt, full_addr, full_addr, full_addr
                ));
            }
        }
    }

    // テンプレート読み込み
    let mut html = fs::read_to_string("templates/index.html").unwrap_or_else(|_| "Template Not Found".to_string());

    // 簡易的な置換処理
    html = html.replace("{{qZip}}", &q_zip)
               .replace("{{qAddr}}", &q_addr)
               .replace("{{rows}}", &rows_html)
               .replace("{{display_results}}", if rows_html.is_empty() { "none" } else { "block" })
               .replace("{{not_found}}", if (!q_zip.is_empty() || !q_addr.is_empty()) && rows_html.is_empty() { "該当なし" } else { "" });

    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("--- Starting Rust Actix-web Service on 8092 ---");

    // データベース接続プールの作成
    let database_url = "mysql://cocozip:BB4-QerHVORyNIzr@127.0.0.1:3306/zipcode_db";
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("Failed to create pool.");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(index)
    })
    .bind("0.0.0.0:8092")?
    .run()
    .await
}
