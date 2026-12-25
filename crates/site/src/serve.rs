//! A tiny local server that mimics GitHub Pages: everything under /portfolio/.

use crate::Result;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path};

pub fn run(dist: &Path) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", 8080))?;
    println!("Serving http://127.0.0.1:8080/portfolio/  (Ctrl+C to stop)");
    for stream in listener.incoming().flatten() {
        let dist = dist.to_owned();
        std::thread::spawn(move || answer(stream, &dist));
    }
    Ok(())
}

fn answer(mut stream: TcpStream, dist: &Path) -> std::io::Result<()> {
    let mut request = String::new();
    BufReader::new(&stream).read_line(&mut request)?;
    let url = request.split_whitespace().nth(1).unwrap_or("/");
    let path = url.split('?').next().unwrap_or("/");
    let relative = match path.strip_prefix("/portfolio/") {
        Some("") => Some("index.html"),
        other => other,
    };
    let file = relative
        .map(Path::new)
        .filter(|p| p.components().all(|c| matches!(c, Component::Normal(_))))
        .map(|p| dist.join(p))
        .filter(|p| p.is_file());
    let (status, file) = match file {
        Some(f) => ("200 OK", f),
        None => ("404 Not Found", dist.join("404.html")),
    };
    let kind = match file.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css",
        Some("js") => "text/javascript",
        Some("wasm") => "application/wasm",
        Some("woff2") => "font/woff2",
        Some("webp") => "image/webp",
        Some("jpg") => "image/jpeg",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("xml") => "application/xml",
        _ => "application/octet-stream",
    };
    let body = fs::read(file)?;
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)
}
