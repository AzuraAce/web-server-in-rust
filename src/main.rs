use std::net::{TcpListener};
use std::io::{Write, Read, BufRead, BufReader};
use std::time::Duration;
use std::fs;

fn main() {
  /* try to bind and panic on error */
  let listener = TcpListener::bind("127.0.0.1:6969").unwrap();

  for stream in listener.incoming() {
    let mut stream = match stream {
      Ok(conn) => conn,
      Err(err) => {
        eprintln!("Error: connection failed: {err}");
        continue;
      },
    };

    /* set read and write timeout of 5 seconds */
    if let Err(err) = stream.set_read_timeout(Some(Duration::from_secs(5))) {
      eprintln!("Error: failed to set read timeout: {err}");
      continue;
    };
    if let Err(err) = stream.set_write_timeout(Some(Duration::from_secs(5))) {
      eprintln!("Error: failed to set write timeout: {err}");
      continue;
    };

    /* only read max 1024 bytes */
    let mut buf_reader = BufReader::new(&stream).take(1024);

    /* read until \r\n\r\n is found */
    let mut http_request = String::new();
    let mut body = "<!doctype html><head>400 Bad Request</head>".to_string();
    let mut response_code = "HTTP/1.1 400 Bad Request".to_string();

    /* read the request by line */
    let _bytes_read = match buf_reader.read_line(&mut http_request) {
      Ok(read) => read,
      Err(err) => {
        eprintln!("Error: failed to read request: {err}");
        continue;
      },
    };
    /* skip empty requests */
    if http_request.is_empty() {
      continue;
    }

    /* parse the http request */
    let mut request_parts = http_request.split_whitespace();
    if let (Some(method), Some(file_path)) = (request_parts.next(), request_parts.next()) {
      if method == "GET" {
        if file_path == "/" || file_path == "/index.html" {
          match fs::read_to_string("index.html") {
            Ok(content) => {
              response_code = "HTTP/1.1 200 OK".to_string();
              body = content;
            },
            Err(_err) => {
              response_code = "HTTP/1.1 404 Not Found".to_string();
              body = "<!doctype html><head>404 not found</head>".to_string();
            }
          }
        } else {
          response_code = "HTTP/1.1 404 Not Found".to_string();
          body = "<!doctype html><head>404 not Found</head>".to_string();
        }
      } else {
        response_code = "HTTP/1.1 405 Method Not Allowed".to_string();
        body = "<!doctype html><head>405 Method Not Allowed</head>".to_string();
      }
    }

    /* respond to connected stream */
    let response = format!("{response_code}\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}", body.len(), body);
    if let Err(err) = stream.write_all(response.as_bytes()) {
      eprintln!("Error: failed to write response: {err}");
    };
  }
}
