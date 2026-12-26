//! Only for measuring. Not part of the program.
use std::cell::RefCell;
use std::io::Write;
use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
static LOG: OnceLock<std::sync::Mutex<Sender<String>>> = OnceLock::new();
thread_local! { static STACK: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; }
pub fn log(line: String) {
    let sender = LOG.get_or_init(|| {
        let (sender, receiver) = channel::<String>();
        std::thread::spawn(move || {
            let path = std::env::temp_dir().join("dp-slow.txt");
            for line in receiver {
                if let Ok(mut file) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                {
                    let _ = writeln!(file, "{line}");
                }
            }
        });
        std::sync::Mutex::new(sender)
    });
    let _ = sender.lock().unwrap().send(line);
}
pub struct Span(Instant, u128);
pub fn span(name: impl Into<String>, limit: u128) -> Span {
    STACK.with(|s| s.borrow_mut().push(name.into()));
    Span(Instant::now(), limit)
}
impl Drop for Span {
    fn drop(&mut self) {
        let elapsed = self.0.elapsed().as_millis();
        let path = STACK.with(|s| {
            let mut s = s.borrow_mut();
            let path = if elapsed >= self.1 {
                s.join(" > ")
            } else {
                String::new()
            };
            s.pop();
            path
        });
        if elapsed >= self.1 {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis()
                % 86_400_000;
            log(format!(
                "{now} {:?} {elapsed} ms {path}",
                std::thread::current().name().unwrap_or("worker")
            ));
        }
    }
}
