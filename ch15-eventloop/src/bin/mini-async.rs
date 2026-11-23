// What async/await really is: a tiny executor in 60 lines.
// Run:  cargo run -p ch15-eventloop --bin mini-async
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

// ANCHOR: waker
/// Our waker: "when the future is ready, un-park this thread".
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}
// ANCHOR_END: waker

// ANCHOR: block_on
/// Runs one future to the end on the current thread.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut polls = 0;
    loop {
        polls += 1;
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => {
                println!("  (finished after {polls} polls)");
                return value;
            }
            // Not ready: sleep until someone calls our waker.
            Poll::Pending => thread::park(),
        }
    }
}
// ANCHOR_END: block_on

// ANCHOR: sleep
/// A future that becomes ready after some time has passed.
struct Sleep {
    until: Instant,
    // The timer thread needs the waker, so both sides share this.
    waker: Arc<Mutex<Option<Waker>>>,
    started: bool,
}

fn sleep(time: Duration) -> Sleep {
    Sleep {
        until: Instant::now() + time,
        waker: Arc::new(Mutex::new(None)),
        started: false,
    }
}

impl Future for Sleep {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if Instant::now() >= self.until {
            return Poll::Ready(());
        }
        // Always store the newest waker, then start the timer once.
        *self.waker.lock().unwrap() = Some(cx.waker().clone());
        if !self.started {
            self.started = true;
            let (until, waker) = (self.until, Arc::clone(&self.waker));
            thread::spawn(move || {
                thread::sleep(
                    until.saturating_duration_since(Instant::now()),
                );
                if let Some(w) = waker.lock().unwrap().take() {
                    w.wake(); // "poll me again, I am ready now"
                }
            });
        }
        Poll::Pending
    }
}
// ANCHOR_END: sleep

// ANCHOR: main
async fn make_tea() -> &'static str {
    println!("  kettle on");
    sleep(Duration::from_millis(300)).await; // the task pauses here
    println!("  water boiled");
    sleep(Duration::from_millis(200)).await; // and here
    "tea is ready"
}

fn main() {
    let start = Instant::now();
    let result = block_on(make_tea());
    println!("  {result} after {:.0?}", start.elapsed());
}
// ANCHOR_END: main
