use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

struct LogEntry {
    ip: String,
    path: String,
    status: u16,
    bytes: u64,
}

fn parse_line(line: &str) -> Option<LogEntry> {
    // A line looks like: IP - - [time] "GET /path HTTP/1.1" 200 512 "-" "agent"
    // Splitting on quotes gives us: prefix, request, status+bytes, ...
    let mut parts = line.split('"');
    let prefix = parts.next()?;
    let request = parts.next()?;
    let suffix = parts.next()?;

    let ip = prefix.split_whitespace().next()?.to_string();

    let mut req = request.split_whitespace();
    req.next()?; // skip the method (GET, POST...)
    let path = req.next()?.to_string();

    let mut nums = suffix.split_whitespace();
    let status = nums.next()?.parse().ok()?;
    let bytes = nums.next()?.parse().unwrap_or(0); // Nginx writes "-" for no body

    Some(LogEntry {
        ip,
        path,
        status,
        bytes,
    })
}

fn main() -> std::io::Result<()> {
    let file = File::open("access.log")?;
    let reader = BufReader::new(file);

    let mut total = 0;
    let mut skipped = 0;
    let mut total_bytes: u64 = 0;
    let mut visitors: HashSet<String> = HashSet::new();
    let mut status_counts: HashMap<u16, u32> = HashMap::new();
    let mut path_counts: HashMap<String, u32> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        total += 1;

        match parse_line(&line) {
            Some(entry) => {
                total_bytes += entry.bytes;
                visitors.insert(entry.ip);
                *status_counts.entry(entry.status).or_insert(0) += 1;
                *path_counts.entry(entry.path).or_insert(0) += 1;
            }
            None => skipped += 1,
        }
    }

    println!("Lines read:      {total}");
    println!("Skipped (bad):   {skipped}");
    println!("Unique visitors: {}", visitors.len());
    println!("Data served:     {total_bytes} bytes\n");

    let mut statuses: Vec<_> = status_counts.into_iter().collect();
    statuses.sort();
    println!("Status codes:");
    for (status, count) in &statuses {
        println!("  {status}  {count}");
    }

    let mut paths: Vec<_> = path_counts.into_iter().collect();
    paths.sort_by(|a, b| b.1.cmp(&a.1));
    println!("\nTop paths:");
    for (path, count) in paths.iter().take(5) {
        println!("  {count:>4}  {path}");
    }

    Ok(())
}
