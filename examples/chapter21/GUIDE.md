# Chapter 21 Guide — Wrap the ThreadPool in a Real Web Server

You built and verified the `ThreadPool` in `task01_thread_pool.rs`. That's the
reusable concurrency core. This guide turns it into the book's actual
**multithreaded web server**. It is *not* auto-checked — you run it and hit it
with a browser / `curl`, because it does real TCP I/O.

> Suggested layout for a real build: put `ThreadPool` in `src/lib.rs` (so it's
> testable + reusable) and the server in `src/main.rs`. Below uses `std` only —
> no crates.

---

## 1. Bind a TCP listener

```rust
use std::net::TcpListener;

let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
```

`bind` returns `Result` — the port may be busy or privileged. `7878` = "rust"
on a phone keypad.

## 2. Accept connections

`listener.incoming()` yields `Result<TcpStream, _>`, one per client:

```rust
for stream in listener.incoming() {
    let stream = stream.unwrap();
    handle_connection(stream);   // single-threaded for now
}
```

## 3. Read & parse the request line

HTTP requests start with a line like `GET / HTTP/1.1`. You only need that first
line to route:

```rust
use std::io::{BufReader, prelude::*};

fn handle_connection(mut stream: std::net::TcpStream) {
    let buf_reader = BufReader::new(&stream);
    let request_line = buf_reader.lines().next().unwrap().unwrap();
    // e.g. "GET / HTTP/1.1"
}
```

## 4. Route: `/` vs everything else (404)

```rust
let (status_line, filename) = if request_line == "GET / HTTP/1.1" {
    ("HTTP/1.1 200 OK", "hello.html")
} else {
    ("HTTP/1.1 404 NOT FOUND", "404.html")
};
```

Create `hello.html` and `404.html` next to the binary (any small HTML works).

## 5. Build and write the response

A valid HTTP response = status line + `Content-Length` header + blank line +
body. `\r\n` is the line terminator.

```rust
use std::fs;

let contents = fs::read_to_string(filename).unwrap();
let length = contents.len();
let response =
    format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");

stream.write_all(response.as_bytes()).unwrap();
```

At this point you have a working **single-threaded** server. Test it:
`cargo run`, then open <http://127.0.0.1:7878> or `curl -v 127.0.0.1:7878`.

## 6. Make it multithreaded — hand each stream to the pool

Now use your `ThreadPool`. Each connection runs on a worker, so a slow request
no longer blocks the others:

```rust
let pool = ThreadPool::new(4);

for stream in listener.incoming() {
    let stream = stream.unwrap();
    pool.execute(move || {
        handle_connection(stream);
    });
}
```

`execute` takes `FnOnce() + Send + 'static`; the `move` closure owns `stream`,
so it satisfies the bounds. Prove concurrency with an artificial slow route:

```rust
use std::{thread, time::Duration};

match &request_line[..] {
    "GET / HTTP/1.1"      => respond_ok(),
    "GET /sleep HTTP/1.1" => { thread::sleep(Duration::from_secs(5)); respond_ok(); }
    _                     => respond_404(),
}
```

Load `/sleep` in one tab and `/` in another — `/` returns immediately while
`/sleep` is still spinning. Single-threaded, the second request would wait.

## 7. Graceful shutdown via `Drop`

The exercise's pool never stops its workers (fine for a test). A real server
should let in-flight requests finish, then join the threads. Two changes:

**(a) Make the sender droppable.** Store it as `Option` so `Drop` can take it:

```rust
struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,   // was: mpsc::Sender<Job>
}
// new():    ThreadPool { workers, sender: Some(sender) }
// execute(): self.sender.as_ref().unwrap().send(job).unwrap();
```

**(b) Make the worker handle joinable.** Store the `JoinHandle` as `Option` too,
so `Drop` can `take()` and `join()` it:

```rust
struct Worker {
    id: usize,
    thread: Option<thread::JoinHandle<()>>,
}
// new(): Worker { id, thread: Some(thread) }
```

**(c) Implement `Drop`:** drop the sender first (closes the channel → each
worker's `recv()` returns `Err` → its loop `break`s), then join each thread:

```rust
impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());            // close the channel

        for worker in &mut self.workers {
            println!("Shutting down worker {}", worker.id);
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();      // wait for it to finish
            }
        }
    }
}
```

Order matters: drop the sender **before** joining. If you join first, the
workers are still blocked in `recv()` waiting for jobs that will never come, and
`join` deadlocks.

To see shutdown actually run, cap the loop with `.take(N)` so `main` returns:

```rust
for stream in listener.incoming().take(2) { /* ... pool.execute ... */ }
// pool drops here → "Shutting down worker 0/1/2/3" prints, threads join
```

---

## Recap

| Step | std type | Role |
|------|----------|------|
| 1–2  | `TcpListener` / `TcpStream` | accept connections |
| 3    | `BufReader` + `.lines()`    | read the request line |
| 4    | `if` / `match`              | route the path |
| 5    | `fs::read_to_string`, `write_all` | serve the response |
| 6    | `ThreadPool::execute`       | one worker per request |
| 7    | `Drop` + `JoinHandle::join` | finish in-flight work, stop cleanly |

That's the whole book's final project. The hard part — the pool, channels,
`Arc<Mutex<Receiver>>`, and `Drop` ordering — is the concurrency you already
verified in task01. 🦀🎉
