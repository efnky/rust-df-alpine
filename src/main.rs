use tiny_http::{Response, Server};

fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let server = Server::http(("0.0.0.0", port)).unwrap();
    println!("Listening on :{port}");
    for req in server.incoming_requests() {
        let _ = req.respond(Response::from_string("rust-df-alpine up\n"));
    }
}
