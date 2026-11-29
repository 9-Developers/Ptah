use axum::{Router, routing::get, serve};
use ptah::{Error, page::index_route};
use tokio::net::TcpListener;

/* ********************************************************************************************** *
 *                                              Main                                              *
 * ********************************************************************************************** */

#[tokio::main]
async fn main() -> Result<(), Error> {
    let app: Router = Router::new().route("/", get(index_route));
    let listener: TcpListener = TcpListener::bind("0.0.0.0:3004").await?;

    serve(listener, app).await?;

    Ok(())
}
