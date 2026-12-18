#[cfg(target_arch = "wasm32")]
fn main() {
    let keep: extern "C" fn(f32) -> i32 = tinytri::apps::freetri::web::tt_freetri_frame;
    std::hint::black_box(keep);
    let keep3d: extern "C" fn(f32) -> i32 = tinytri::apps::tinyblend::tt_tinyblend_frame;
    std::hint::black_box(keep3d);
    let keep_import: extern "C" fn(*const u8, usize) -> i32 = tinytri::apps::tinyblend::tt_import;
    std::hint::black_box(keep_import);
    let keep_alloc: extern "C" fn(usize) -> *mut u8 = tinytri::apps::tinyblend::tt_alloc;
    std::hint::black_box(keep_alloc);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    host::serve();
}

#[cfg(not(target_arch = "wasm32"))]
mod host {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};

    const INDEX: &[u8] = include_bytes!("../../index.html");
    const WEBPLAY: &[u8] = include_bytes!("../../webplay/index.html");
    const SCRIPT: &[u8] = include_bytes!("../../web/tinytri.js");
    const WASM: &[u8] = include_bytes!("../../web/tinytri_web.wasm");
    const DOCS: &[u8] = include_bytes!("../../docs/index.html");
    const PORT: u16 = 6787;

    pub fn serve() {
        let addr = format!("127.0.0.1:{PORT}");
        let listener = match TcpListener::bind(&addr) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("web: cannot bind {addr}: {e}");
                return;
            }
        };
        let url = format!("http://{addr}/");
        println!("tinytri running at {url}");
        open_browser(&url);
        for stream in listener.incoming() {
            match stream {
                Ok(s) => {
                    std::thread::spawn(move || handle(s));
                }
                Err(e) => eprintln!("web: accept failed: {e}"),
            }
        }
    }

    fn handle(mut stream: TcpStream) {
        let mut buf = [0u8; 4096];
        let n = match stream.read(&mut buf) {
            Ok(n) => n,
            Err(_) => return,
        };
        let request = String::from_utf8_lossy(&buf[..n]);
        let mut parts = request.lines().next().unwrap_or("").split_whitespace();
        let method = parts.next().unwrap_or("");
        let target = parts.next().unwrap_or("/");
        if method != "GET" && method != "HEAD" {
            respond(&mut stream, "405 Method Not Allowed", "text/plain; charset=utf-8", b"method not allowed", false);
            return;
        }
        let path = target.split('?').next().unwrap_or("/");
        let (status, ctype, body): (&str, &str, &[u8]) = match path {
            "/" | "/index.html" => ("200 OK", "text/html; charset=utf-8", INDEX),
            "/webplay" | "/webplay/" | "/webplay/index.html" => ("200 OK", "text/html; charset=utf-8", WEBPLAY),
            "/docs" | "/docs/" | "/docs/index.html" => ("200 OK", "text/html; charset=utf-8", DOCS),
            "/web/tinytri.js" | "/tinytri.js" => ("200 OK", "text/javascript; charset=utf-8", SCRIPT),
            "/web/tinytri_web.wasm" | "/tinytri_web.wasm" => ("200 OK", "application/wasm", WASM),
            "/favicon.ico" => ("204 No Content", "image/x-icon", b""),
            _ => ("404 Not Found", "text/plain; charset=utf-8", b"not found"),
        };
        respond(&mut stream, status, ctype, body, method == "HEAD");
    }

    fn respond(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8], head: bool) {
        let header = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(header.as_bytes());
        if !head {
            let _ = stream.write_all(body);
        }
        let _ = stream.flush();
    }

    fn open_browser(url: &str) {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        }
    }
}
