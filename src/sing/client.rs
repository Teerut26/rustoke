//! Starting, talking to and stopping the separation worker. A worker that
//! crashes, hangs (a GPU reset) or cannot start on the GPU is replaced by one on
//! the CPU for the rest of the session.

use std::ffi::OsString;
use std::io::{BufReader, BufWriter};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::{Model, files, proto, worker};

/// Left and right.
pub type Planar = (Vec<f32>, Vec<f32>);

/// A worker taking longer than this is hung. The first start on a GPU also
/// prepares the model for it, which can be slow.
const LOAD_LIMIT: Duration = Duration::from_secs(120);
const SEGMENT_LIMIT: Duration = Duration::from_secs(45);

/// What the model runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ep {
    Cpu,
    DirectMl,
    CoreMl,
}

impl Ep {
    /// The GPU path this platform has, if any.
    pub fn preferred() -> Ep {
        if cfg!(windows) {
            Ep::DirectMl
        } else if cfg!(target_os = "macos") {
            Ep::CoreMl
        } else {
            Ep::Cpu
        }
    }

    pub fn arg(self) -> &'static str {
        match self {
            Ep::Cpu => "cpu",
            Ep::DirectMl => "dml",
            Ep::CoreMl => "coreml",
        }
    }

    pub fn from_arg(s: &str) -> Option<Ep> {
        [Ep::Cpu, Ep::DirectMl, Ep::CoreMl]
            .into_iter()
            .find(|e| e.arg() == s)
    }

    pub fn code(self) -> u32 {
        self as u32
    }
}

/// A running worker.
pub trait Conn: Send {
    fn separate(&mut self, rate: u32, l: &[f32], r: &[f32]) -> Result<Planar, String>;
}

type Spawn = Box<dyn FnMut(Ep, &'static Model) -> Result<Box<dyn Conn>, String> + Send>;

pub struct Client {
    spawn: Spawn,
    conn: Option<(Box<dyn Conn>, &'static Model)>,
    ep: Ep,
}

impl Client {
    pub fn new() -> Self {
        Self::with(Box::new(spawn_child), Ep::preferred())
    }

    fn with(spawn: Spawn, ep: Ep) -> Self {
        Self {
            spawn,
            conn: None,
            ep,
        }
    }

    pub fn running(&self) -> bool {
        self.conn.is_some()
    }

    /// Stop the worker, giving back all its memory.
    pub fn stop(&mut self) {
        self.conn = None;
    }

    /// Have a worker running with `model`, moving to the CPU if the GPU fails.
    pub fn start(&mut self, model: &'static Model) -> Result<&mut dyn Conn, String> {
        if self.conn.as_ref().is_some_and(|(_, m)| m.id != model.id) {
            self.stop();
        }
        if self.conn.is_none() {
            let conn = match (self.spawn)(self.ep, model) {
                Err(e) if self.ep != Ep::Cpu => {
                    self.fall_back(&e);
                    (self.spawn)(self.ep, model)?
                }
                started => started?,
            };
            self.conn = Some((conn, model));
        }
        let (conn, _) = self.conn.as_mut().ok_or("no worker")?;
        Ok(conn.as_mut())
    }

    fn fall_back(&mut self, error: &str) {
        eprintln!("[sing] ใช้ {} ไม่ได้ เปลี่ยนไปใช้ซีพียู: {error}", self.ep.arg());
        self.ep = Ep::Cpu;
    }

    /// The vocal of one segment. A failing GPU worker is replaced by a CPU one;
    /// a failing CPU worker is restarted once.
    pub fn separate(
        &mut self,
        model: &'static Model,
        rate: u32,
        (l, r): (&[f32], &[f32]),
    ) -> Result<Planar, String> {
        let first = match self.start(model)?.separate(rate, l, r) {
            Ok(vocal) => return Ok(vocal),
            Err(e) => e,
        };
        self.stop();
        if self.ep != Ep::Cpu {
            self.fall_back(&first);
        }
        let again = self.start(model)?.separate(rate, l, r);
        if again.is_err() {
            self.stop();
        }
        again
    }
}

/// The worker process, killed when dropped.
pub struct ChildConn {
    child: Arc<Mutex<Child>>,
    /// When the worker has to be done with what it is doing.
    deadline: Arc<Mutex<Option<Instant>>>,
    stdin: BufWriter<ChildStdin>,
    stdout: BufReader<ChildStdout>,
}

impl Drop for ChildConn {
    fn drop(&mut self) {
        let mut child = self.child.lock().unwrap();
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl ChildConn {
    /// Start this program as the worker `flag` and wait for its model to load on `ep`.
    pub fn spawn(flag: &str, args: &[OsString], ep: Ep, log: &str) -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|e| format!("หาตำแหน่งโปรแกรมไม่พบ: {e}"))?;
        let log = std::fs::File::create(files::dir().join(log))
            .map_or_else(|_| Stdio::null(), Stdio::from);
        let mut cmd = Command::new(exe);
        cmd.arg(flag)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
            cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("เริ่มตัวแยกเสียงไม่สำเร็จ: {e}"))?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            return Err("เริ่มตัวแยกเสียงไม่สำเร็จ".to_string());
        };
        let mut conn = ChildConn {
            child: Arc::new(Mutex::new(child)),
            deadline: Arc::default(),
            stdin: BufWriter::with_capacity(1 << 20, stdin),
            stdout: BufReader::with_capacity(1 << 20, stdout),
        };
        conn.watch();
        let got = conn.within(LOAD_LIMIT, |conn| proto::read_ready(&mut conn.stdout))?;
        if got != ep.code() {
            return Err(format!("ตัวแยกเสียงเริ่มผิดแบบ ({got})"));
        }
        Ok(conn)
    }

    /// Send one part of a song and wait for the answer.
    pub fn ask(&mut self, rate: u32, l: &[f32], r: &[f32]) -> Result<Planar, String> {
        self.within(SEGMENT_LIMIT, |conn| {
            proto::write_request(&mut conn.stdin, rate, l, r)?;
            proto::read_vocal(&mut conn.stdout)
        })
    }

    /// Run `work` on the pipes; a worker over the limit is killed, which ends it.
    fn within<T>(
        &mut self,
        limit: Duration,
        work: impl FnOnce(&mut Self) -> std::io::Result<T>,
    ) -> Result<T, String> {
        *self.deadline.lock().unwrap() = Some(Instant::now() + limit);
        let done = work(self);
        *self.deadline.lock().unwrap() = None;
        done.map_err(|e| format!("ตัวแยกเสียงหยุดทำงาน: {e}"))
    }

    /// Kill the worker once it is past its deadline.
    fn watch(&self) {
        let (child, deadline) = (Arc::downgrade(&self.child), self.deadline.clone());
        let _ = thread::Builder::new()
            .name("sing-watch".to_string())
            .spawn(move || {
                while let Some(child) = child.upgrade() {
                    if deadline.lock().unwrap().is_some_and(|d| d < Instant::now()) {
                        eprintln!("[sing] ตัวแยกเสียงค้าง กำลังปิด");
                        let _ = child.lock().unwrap().kill();
                        return;
                    }
                    drop(child);
                    thread::sleep(Duration::from_millis(500));
                }
            });
    }
}

impl Conn for ChildConn {
    fn separate(&mut self, rate: u32, l: &[f32], r: &[f32]) -> Result<Planar, String> {
        let vocal = self.ask(rate, l, r)?;
        if vocal.0.len() != l.len() {
            return Err("ตัวแยกเสียงตอบเสียงร้องมาไม่ครบ".to_string());
        }
        Ok(vocal)
    }
}

/// CPU threads for a CPU worker: half the cores, 2 to 4.
fn threads() -> usize {
    thread::available_parallelism()
        .map_or(2, |n| n.get() / 2)
        .clamp(2, 4)
}

/// Start a worker and wait for it to load its model.
fn spawn_child(ep: Ep, model: &'static Model) -> Result<Box<dyn Conn>, String> {
    let started = Instant::now();
    let args = [
        files::runtime_dir().into_os_string(),
        files::model_path(model).into_os_string(),
        model.id.into(),
        ep.arg().into(),
        threads().to_string().into(),
    ];
    let conn = ChildConn::spawn(worker::FLAG, &args, ep, "worker.log")?;
    eprintln!(
        "[sing] โหลดโมเดล {} บน {} แล้ว ({:.1}s)",
        model.id,
        ep.arg(),
        started.elapsed().as_secs_f32()
    );
    Ok(Box::new(conn))
}

#[cfg(test)]
mod tests {
    use super::super::MODELS;
    use super::*;

    /// A pretend worker: halves the input, failing after `left` segments.
    struct Fake {
        left: usize,
    }

    impl Conn for Fake {
        fn separate(&mut self, _: u32, l: &[f32], r: &[f32]) -> Result<Planar, String> {
            self.left = self.left.checked_sub(1).ok_or("crashed")?;
            let half = |s: &[f32]| s.iter().map(|v| v * 0.5).collect();
            Ok((half(l), half(r)))
        }
    }

    type Started = Arc<Mutex<Vec<(Ep, &'static str)>>>;

    /// `gpu`, `cpu`: segments a worker there lasts, or `None` if it cannot start.
    fn client(gpu: Option<usize>, cpu: Option<usize>) -> (Client, Started) {
        let started = Started::default();
        let log = started.clone();
        let spawn = Box::new(move |ep, model: &'static Model| {
            log.lock().unwrap().push((ep, model.id));
            let left = if ep == Ep::Cpu { cpu } else { gpu };
            let left = left.ok_or("no device")?;
            Ok(Box::new(Fake { left }) as Box<dyn Conn>)
        });
        (Client::with(spawn, Ep::DirectMl), started)
    }

    fn run(client: &mut Client, model: usize) -> Result<Planar, String> {
        client.separate(&MODELS[model], 44_100, (&[1.0], &[0.5]))
    }

    #[test]
    fn a_failing_gpu_is_replaced_by_the_cpu() {
        for gpu in [None, Some(1)] {
            let (mut client, started) = client(gpu, Some(9));
            for _ in 0..3 {
                assert_eq!(run(&mut client, 0).unwrap(), (vec![0.5], vec![0.25]));
            }
            let eps: Vec<Ep> = started.lock().unwrap().iter().map(|s| s.0).collect();
            assert_eq!(eps, [Ep::DirectMl, Ep::Cpu]);
        }
    }

    #[test]
    fn a_failing_cpu_worker_is_restarted_once_a_segment() {
        let (mut client, started) = client(None, Some(0));
        assert_eq!(run(&mut client, 0).unwrap_err(), "crashed");
        assert_eq!(started.lock().unwrap().len(), 3);
        assert!(!client.running());
    }

    #[test]
    fn another_model_needs_another_worker() {
        let (mut client, started) = client(Some(9), None);
        for model in [0, 0, 1] {
            run(&mut client, model).unwrap();
        }
        let ids: Vec<&str> = started.lock().unwrap().iter().map(|s| s.1).collect();
        assert_eq!(ids, [MODELS[0].id, MODELS[1].id]);
    }
}
