use hackclub_auth_api::HCAuth;
use rocket::{
    http::{Cookie, CookieJar, Status},
    response::Redirect,
};
use rocket_dyn_templates::{context, Template};
use time::{Duration, OffsetDateTime};

#[macro_use]
extern crate rocket;

#[get("/")]
fn index() -> Template {
    Template::render("index", context! {})
}

#[get("/login")]
async fn login() -> Redirect {
    let redirect_url = HCAuth::new().get_oauth_uri(&[
        "openid",
        "profile",
        "email",
        "name",
        "slack_id",
        "verification_status",
    ]);
    Redirect::to(redirect_url)
}

#[get("/oauth/callback?<code..>")]
async fn callback(code: String, jar: &CookieJar<'_>) -> Result<Redirect, Status> {
    let auth = HCAuth::new();
    let token = auth.exchange_code(code).await.unwrap();
    match auth.verify_jwt_token(token.id_token).await {
        Ok(claims) => {
            let exp_time = OffsetDateTime::from_unix_timestamp(claims.exp as i64)
                .map_err(|_| Status::InternalServerError)?;
            let now = OffsetDateTime::now_utc();
            if exp_time < now || claims.iss != "https://auth.hackclub.com" {
                return Err(Status::Unauthorized);
            }
        }
        _ => return Err(Status::Unauthorized),
    };
    let one_hour = OffsetDateTime::now_utc() + Duration::hours(1);
    match token.access_token {
        Some(v) => jar.add_private(
            Cookie::build(("token", v))
                .path("/")
                .secure(true)
                .http_only(true)
                .expires(one_hour)
                .build(),
        ),
        None => return Err(Status::Unauthorized),
    };

    Ok(Redirect::to(uri!("/profile")))
}

#[get("/profile")]
async fn profile(jar: &CookieJar<'_>) -> Result<Template, Status> {
    let token = match jar.get_private("token") {
        Some(v) => v.value().to_owned(),
        None => return Err(Status::Unauthorized),
    };
    let auth = HCAuth::new();
    let api_response = match auth.get_identity(token.to_string()).await {
        Ok(resp) => resp,
        Err(_) => return Err(Status::Unauthorized),
    };

    Ok(Template::render(
        "callback",
        context! { identity: api_response.identity, scopes: api_response.scopes },
    ))
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .attach(Template::fairing())
        .configure(rocket::Config::figment().merge(("port", 8080)))
        .mount("/", routes![index, login, callback, profile])
}
