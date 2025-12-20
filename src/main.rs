#[macro_use]
extern crate rocket;

use rocket::fs::FileServer;
use rocket::Request;
use rocket::http::Status;
use rocket::response::Redirect;
use rocket_dyn_templates::{Template, context};

#[get("/")]
fn index() -> Template {
    Template::render("index", context! {})
}

#[get("/login")]
fn login() -> Template {
    Template::render("login", context! {is_error: false})
}

#[get("/register")]
fn register() -> Template {
    Template::render("register", context! {is_error: false})
}

#[get("/my-account")]
fn my_account() -> Redirect {
    Redirect::to("/login")
}

#[catch(default)]
fn catch_default(status: Status, req: &Request) -> Template {
    Template::render(
        "base_error",
        context! {
            status_code: status.code.to_string(),
            status_message: match status.reason() {
                Some(reason) => reason,
                _ => "No Reason Available"
            }
        },
    )
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .mount("/", routes![index, login, register, my_account])
        .mount("/public", FileServer::from("public"))
        .register("/", catchers![catch_default])
        .attach(Template::fairing())
}
