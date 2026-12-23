//! A file on its way: the download writes into it, in any order, while the
//! decoder reads it from the start and waits for what is not there yet.

use std::io::{self, Read};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Default)]
pub struct Incoming {
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    data: Vec<u8>,
    /// What has arrived: byte ranges in order, with gaps between them.
    parts: Vec<(usize, usize)>,
    end: End,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum End {
    #[default]
    Open,
    Complete,
    Failed,
}

impl Incoming {
    /// Keep `bytes` of the file from `at` on. Writing a part twice is fine.
    pub fn write(&self, at: usize, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let mut state = self.state.lock().unwrap();
        let end = at + bytes.len();
        if state.data.len() < end {
            state.data.resize(end, 0);
        }
        state.data[at..end].copy_from_slice(bytes);
        let (mut from, mut to) = (at, end);
        state.parts.retain(|&(a, b)| {
            let apart = b < from || a > to;
            if !apart {
                (from, to) = (from.min(a), to.max(b));
            }
            apart
        });
        let index = state.parts.partition_point(|&(a, _)| a < from);
        state.parts.insert(index, (from, to));
        self.changed.notify_all();
    }

    /// Everything has arrived.
    pub fn finish(&self) {
        self.close(End::Complete);
    }

    /// The rest will not come: readers get an error where the data ends.
    pub fn fail(&self) {
        self.close(End::Failed);
    }

    fn close(&self, end: End) {
        let mut state = self.state.lock().unwrap();
        if state.end == End::Open {
            state.end = end;
        }
        self.changed.notify_all();
    }

    pub fn reader(self: &Arc<Self>) -> IncomingReader {
        IncomingReader {
            file: self.clone(),
            position: 0,
        }
    }

    #[cfg(test)]
    pub fn bytes(&self) -> Vec<u8> {
        self.state.lock().unwrap().data.clone()
    }
}

/// Reads an `Incoming` from the start. Blocks, so not for async tasks.
pub struct IncomingReader {
    file: Arc<Incoming>,
    position: usize,
}

impl Read for IncomingReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut state = self.file.state.lock().unwrap();
        loop {
            let at = self.position;
            let part = state.parts.iter().find(|(a, b)| (*a..*b).contains(&at));
            if let Some(&(_, end)) = part {
                let n = buf.len().min(end - at);
                buf[..n].copy_from_slice(&state.data[at..at + n]);
                self.position += n;
                return Ok(n);
            }
            match state.end {
                End::Open => state = self.file.changed.wait(state).unwrap(),
                End::Complete => return Ok(0),
                End::Failed => return Err(io::ErrorKind::ConnectionAborted.into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reader_waits_for_parts_in_any_order() {
        let file = Arc::new(Incoming::default());
        let mut reader = file.reader();
        let read = std::thread::spawn(move || {
            let mut all = Vec::new();
            reader.read_to_end(&mut all).map(|_| all)
        });
        file.write(4, b"efgh");
        file.write(0, b"ab");
        file.write(0, b"abcd");
        file.finish();
        assert_eq!(read.join().unwrap().unwrap(), b"abcdefgh");
        assert_eq!(file.state.lock().unwrap().parts, [(0, 8)]);
    }

    #[test]
    fn a_failed_download_is_an_error_after_what_arrived() {
        let file = Arc::new(Incoming::default());
        file.write(0, b"ab");
        file.write(3, b"d");
        file.fail();
        file.finish();
        let mut reader = file.reader();
        let mut all = Vec::new();
        assert!(reader.read_to_end(&mut all).is_err());
        assert_eq!(all, b"ab");
    }
}
