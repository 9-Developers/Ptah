use axum::{Router, routing::get, serve};
use nine_dev_site_lib::{catalog::SiteCatalog, serving::asset_router};
use ptah::Error;
use tokio::net::TcpListener;

mod viewer;

const APP_CSS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/public/app.css"));
static ASSETS: SiteCatalog = include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/* ********************************************************************************************** *
 *                                              Main                                              *
 * ********************************************************************************************** */

#[tokio::main]
async fn main() -> Result<(), Error> {
    let app: Router = Router::new()
        .route("/", get(viewer::index_route))
        .merge(asset_router(&ASSETS, |source| {
            (source == "app.css").then_some(APP_CSS)
        }));
    let listener: TcpListener = TcpListener::bind("0.0.0.0:3005").await?;

    serve(listener, app).await?;

    Ok(())
}
