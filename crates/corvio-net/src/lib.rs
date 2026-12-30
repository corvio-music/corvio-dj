//! Messages between a few computers. One hosts and has a code; whoever has
//! the code can join. Everything is encrypted from end to end. The others
//! can see your internet address, as in any direct call.
//!
//! What is received comes from strangers: it is bytes of a limited length
//! here, and `corvio_core::room` checks what they mean.

use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use iroh::endpoint::{presets, Connection, RecvStream, SendStream};
use iroh::{Endpoint, EndpointId};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

const NAME: &[u8] = b"corvio/room/1";
/// More would be a crowd, and a way to fill the memory of the host.
pub const MOST: usize = 12;
/// Bytes of a message, at most.
const LONGEST: usize = 24 << 20;

#[derive(Debug, PartialEq)]
pub enum Event {
    /// Hosting; others join with this.
    Code(String),
    /// Someone is here. For a guest that is the host, number 0.
    Came(u64),
    Left(u64),
    Got(u64, Vec<u8>),
    /// It is over, and why.
    Failed(String),
}

type Bytes = Arc<Vec<u8>>;

/// Drop it to leave.
pub struct Line {
    out: UnboundedSender<(Option<u64>, Bytes)>,
    pub events: Receiver<Event>,
}

impl Line {
    /// To one, or to everyone.
    pub fn send(&self, to: Option<u64>, bytes: Vec<u8>) {
        let _ = self.out.send((to, Arc::new(bytes)));
    }
}

/// `wake` is called for each event, from another thread.
pub fn host(wake: impl Fn() + Send + 'static) -> Line {
    start(None, wake)
}

pub fn join(code: &str, wake: impl Fn() + Send + 'static) -> Line {
    start(Some(code.trim().to_string()), wake)
}

/// Events and the bell that goes with them.
struct Tell(Sender<Event>, Box<dyn Fn() + Send>);

impl Tell {
    fn tell(&self, e: Event) {
        let _ = self.0.send(e);
        (self.1)();
    }
}

fn start(code: Option<String>, wake: impl Fn() + Send + 'static) -> Line {
    let (out, sends) = unbounded_channel();
    let (tx, events) = channel();
    let tell = Tell(tx, Box::new(wake));
    std::thread::spawn(move || {
        let run = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();
        let res = match run {
            Ok(run) => run.block_on(go(code, sends, &tell)),
            Err(e) => Err(e.into()),
        };
        if let Err(e) = res {
            tell.tell(Event::Failed(format!("{e:#}")));
        }
    });
    Line { out, events }
}

/// What the tasks of the connections say to the one that keeps them all.
enum Note {
    Came(Connection, SendStream, RecvStream),
    Got(u64, Vec<u8>),
    Left(u64),
}

async fn go(
    code: Option<String>,
    mut sends: UnboundedReceiver<(Option<u64>, Bytes)>,
    tell: &Tell,
) -> Result<()> {
    let guest = code.is_some();
    let id = code.map(|c| c.parse::<EndpointId>());
    let id = id.transpose().map_err(|_| anyhow!("that is not a code"))?;
    let end = Endpoint::builder(presets::N0)
        .alpns(vec![NAME.to_vec()])
        .bind()
        .await
        .map_err(|e| anyhow!("{e}"))?;
    let (notes, mut noted) = unbounded_channel();
    if let Some(id) = id {
        let joined = tokio::time::timeout(Duration::from_secs(25), meet(&end, id)).await;
        let (c, s, r) = joined.context("nobody answers")??;
        let _ = notes.send(Note::Came(c, s, r));
    } else {
        // Without a relay only this network can reach it, which may do.
        let _ = tokio::time::timeout(Duration::from_secs(12), end.online()).await;
        tell.tell(Event::Code(end.id().to_string()));
        let (end, notes) = (end.clone(), notes.clone());
        tokio::spawn(async move {
            while let Some(c) = end.accept().await {
                let notes = notes.clone();
                tokio::spawn(async move {
                    // Whoever says nothing is not waited for.
                    let come = async {
                        let c = c.await.ok()?;
                        let (s, mut r) = c.accept_bi().await.ok()?;
                        let mut first = [0];
                        r.read_exact(&mut first).await.ok()?;
                        Some((c, s, r))
                    };
                    let come = tokio::time::timeout(Duration::from_secs(10), come).await;
                    if let Ok(Some((c, s, r))) = come {
                        let _ = notes.send(Note::Came(c, s, r));
                    }
                });
            }
        });
    }

    let mut all: HashMap<u64, (Connection, UnboundedSender<Bytes>)> = HashMap::new();
    let mut next = if guest { 0 } else { 1 };
    loop {
        tokio::select! {
            s = sends.recv() => {
                let Some((to, bytes)) = s else { break };
                for (id, (_, out)) in &all {
                    if to.is_none_or(|t| t == *id) {
                        let _ = out.send(bytes.clone());
                    }
                }
            }
            n = noted.recv() => match n {
                Some(Note::Came(c, s, _)) if all.len() + 1 >= MOST => {
                    drop(s);
                    c.close(1u32.into(), b"full");
                }
                Some(Note::Came(c, s, r)) => {
                    let id = next;
                    next += 1;
                    let (out, todo) = unbounded_channel();
                    tokio::spawn(write(s, todo));
                    tokio::spawn(read(r, id, notes.clone()));
                    all.insert(id, (c, out));
                    tell.tell(Event::Came(id));
                }
                Some(Note::Got(id, bytes)) => tell.tell(Event::Got(id, bytes)),
                Some(Note::Left(id)) => {
                    all.remove(&id);
                    tell.tell(Event::Left(id));
                    if guest {
                        anyhow::bail!("The room is closed");
                    }
                }
                None => break,
            }
        }
    }
    for (c, _) in all.values() {
        c.close(0u32.into(), b"left");
    }
    let _ = tokio::time::timeout(Duration::from_secs(2), end.close()).await;
    Ok(())
}

async fn meet(end: &Endpoint, id: EndpointId) -> Result<(Connection, SendStream, RecvStream)> {
    let c = end.connect(id, NAME).await;
    let c = c.map_err(|e| anyhow!("no way to the host: {e}"))?;
    let (mut s, r) = c.open_bi().await?;
    // The other side learns of a stream with its first byte.
    s.write_all(&[1]).await?;
    Ok((c, s, r))
}

async fn write(mut s: SendStream, mut todo: UnboundedReceiver<Bytes>) {
    while let Some(b) = todo.recv().await {
        let long = (b.len() as u32).to_le_bytes();
        if s.write_all(&long).await.is_err() || s.write_all(&b).await.is_err() {
            return;
        }
    }
    let _ = s.finish();
}

async fn read(mut r: RecvStream, id: u64, notes: UnboundedSender<Note>) {
    loop {
        let mut long = [0; 4];
        if r.read_exact(&mut long).await.is_err() {
            break;
        }
        let long = u32::from_le_bytes(long) as usize;
        if long > LONGEST {
            break;
        }
        // Grown as it comes: a promise of much is not worth memory yet.
        let mut bytes = Vec::new();
        while bytes.len() < long {
            let from = bytes.len();
            bytes.resize((from + (64 << 10)).min(long), 0);
            if r.read_exact(&mut bytes[from..]).await.is_err() {
                let _ = notes.send(Note::Left(id));
                return;
            }
        }
        if notes.send(Note::Got(id, bytes)).is_err() {
            return;
        }
    }
    let _ = notes.send(Note::Left(id));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(l: &Line) -> Event {
        l.events.recv_timeout(Duration::from_secs(40)).unwrap()
    }

    #[test]
    fn nonsense_is_no_code() {
        let l = join("hello", || {});
        assert_eq!(wait(&l), Event::Failed("that is not a code".into()));
    }

    /// Over the real internet: not for every test run.
    #[test]
    #[ignore]
    fn two_meet_and_talk() {
        let a = host(|| {});
        let Event::Code(code) = wait(&a) else {
            panic!("no code")
        };
        let b = join(&code, || {});
        assert_eq!(wait(&b), Event::Came(0));
        assert_eq!(wait(&a), Event::Came(1));
        let long: Vec<u8> = (0..700_000u32).map(|i| i as u8).collect();
        b.send(None, long.clone());
        assert_eq!(wait(&a), Event::Got(1, long));
        a.send(Some(1), b"hello".to_vec());
        assert_eq!(wait(&b), Event::Got(0, b"hello".to_vec()));
        drop(a);
        assert_eq!(wait(&b), Event::Left(0));
    }
}
