//! torx-lock: ext-session-lock client. v0.1 ships the crate seam only;
//! the real client takes a lock via ext-session-lock-v1 in its own
//! process so a crash keeps the session locked.

fn main() {
    eprintln!("torx-lock: the lock screen ships with milestone C10");
    std::process::exit(1);
}
