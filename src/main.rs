use std::{collections::BTreeMap, io::{BufRead, BufReader, Write}, os::unix::net::UnixListener};
fn main() {
    let listener = UnixListener::bind("/tmp/ini-merge.sock").unwrap();
    for stream in listener.incoming().flatten() {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut sec = String::from("default");
        for line in BufReader::new(stream).lines().flatten() {
            let t = line.trim();
            if t.starts_with('[') && t.ends_with(']') { sec = t[1..t.len()-1].to_string(); }
            else if t.contains('=') { map.entry(sec.clone()).or_default().push(t.to_string()); }
        }
        for (k, v) in map { if writeln!(std::io::stdout(), "{{\"section\":\"{}\",\"count\":{}}}", k, v.len()).is_err() { return; } }
    }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
