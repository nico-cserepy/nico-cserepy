//! host: shows the graph of a repository on a page that only this computer can open.
//! host <repository> <newest commit> [<commit that is already published>] [<port>], in the folder that holds canvas and encoder.wasm
use std::{env, fs, io::*, net::{TcpListener, TcpStream}, process::*};

fn git(place: &str, args: &[&str], input: Vec<u8>) -> Vec<u8> {
    let mut child = Command::new("git").arg("-C").arg(place).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut door = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || { door.write_all(&input).ok(); });
    let out = child.wait_with_output().unwrap().stdout;
    writer.join().unwrap();
    out
}
/// The published things come first, so everything after one number is new.
fn objects(place: &str, newest: &str, published: Option<&String>) -> (usize, Vec<u8>) {
    let list = |args: &[&str]| git(place, &[&["rev-list", "--objects", "--no-object-names"], args].concat(), vec![]);
    let old = published.map_or(vec![], |p| list(&[p]));
    let new = published.map_or_else(|| list(&[newest]), |p| list(&[newest, &format!("^{p}")]));
    let known: std::collections::HashSet<&[u8]> = old.split(|b| *b == b'\n').collect();
    let mut names = old.clone();
    for name in new.split(|b| *b == b'\n').filter(|n| !known.contains(n)) { names.extend(name); names.push(b'\n') }
    (old.split(|b| *b == b'\n').filter(|n| !n.is_empty()).count(), git(place, &["cat-file", "--batch"], names))
}
fn answer(mut door: TcpStream, things: &(usize, Vec<u8>)) -> Option<()> {
    let mut line = String::new();
    let mut request = BufReader::new(door.try_clone().ok()?);
    request.read_line(&mut line).ok()?;
    // A page from outside can give this computer a name of its own and then read what stands here. So only the two real names get an answer.
    let (mut name, own) = (String::new(), door.local_addr().ok()?);
    loop {
        let mut row = String::new();
        if request.read_line(&mut row).ok()? < 3 { break }
        if let Some(asked) = row.to_ascii_lowercase().strip_prefix("host:") { name = asked.trim().into() }
    }
    if name != own.to_string() && name != format!("localhost:{}", own.port()) { write!(door, "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok()?; return None }
    let path = line.split(' ').nth(1)?.split('?').next()?.to_string();
    // Only these five paths have an answer, and every answer is something to read.
    let (kind, body) = match path.as_str() {
        "/" => ("text/html; charset=utf-8", fs::read("canvas/index.html").ok()?),
        "/main.wgsl" => ("text/plain; charset=utf-8", fs::read("canvas/main.wgsl").ok()?),
        "/encoder.wasm" => ("application/wasm", fs::read("encoder.wasm").ok()?),
        "/objects" => ("application/octet-stream", things.1.clone()),
        "/published" => ("text/plain", things.0.to_string().into_bytes()),
        _ => { write!(door, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok()?; return None }
    };
    write!(door, "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len()).ok()?;
    door.write_all(&body).ok()
}
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let things = objects(&args[0], &args[1], args.get(2));
    let door = TcpListener::bind(("127.0.0.1", args.get(3).map_or(8790, |p| p.parse().unwrap()))).unwrap();
    println!("http://{}", door.local_addr().unwrap());
    std::thread::scope(|s| for one in door.incoming().flatten() { s.spawn(|| answer(one, &things)); })
}
