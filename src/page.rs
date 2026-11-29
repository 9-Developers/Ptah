use askama::Template;
use axum::{http::StatusCode, response::Html};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

#[derive(Template)]
#[template(path = "index.html")]
struct HomePage {}

/* ********************************************************************************************** *
 *                                        Public functions                                        *
 * ********************************************************************************************** */

pub async fn index_route() -> Result<Html<String>, StatusCode> {
    let page: HomePage = HomePage {};

    Ok(Html(
        page.render()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    ))
}
