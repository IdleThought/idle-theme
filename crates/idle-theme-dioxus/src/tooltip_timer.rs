//! Zero-dependency shared timer scheduler for optional tooltip and copy-feedback delays.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

/// Sleeps for `ms` milliseconds on non-WASM targets using a single shared timer thread.
///
/// Returns immediately with zero allocations or threads when `ms == 0`.
pub(crate) async fn sleep_ms(ms: u32) {
    if ms == 0 {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std_sleep_ms(ms).await;
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
static TIMER_THREAD_SPAWNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(not(target_arch = "wasm32"))]
struct TimerShared {
    done: bool,
    cancelled: bool,
    waker: Option<Waker>,
}

#[cfg(not(target_arch = "wasm32"))]
struct PendingTimer {
    deadline: Instant,
    seq: u64,
    shared: Arc<Mutex<TimerShared>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl PartialEq for PendingTimer {
    fn eq(&self, other: &Self) -> bool {
        self.deadline == other.deadline && self.seq == other.seq
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Eq for PendingTimer {}

#[cfg(not(target_arch = "wasm32"))]
impl PartialOrd for PendingTimer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Ord for PendingTimer {
    fn cmp(&self, other: &Self) -> Ordering {
        self.deadline
            .cmp(&other.deadline)
            .then_with(|| self.seq.cmp(&other.seq))
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct TimerScheduler {
    queue: Mutex<BinaryHeap<Reverse<PendingTimer>>>,
    wake_cv: Condvar,
    next_seq: AtomicU64,
}

#[cfg(not(target_arch = "wasm32"))]
impl TimerScheduler {
    fn global() -> Option<&'static Arc<Self>> {
        static SCHEDULER: OnceLock<Option<Arc<TimerScheduler>>> = OnceLock::new();
        SCHEDULER.get_or_init(Self::start).as_ref()
    }

    fn start() -> Option<Arc<Self>> {
        let scheduler = Arc::new(Self {
            queue: Mutex::new(BinaryHeap::new()),
            wake_cv: Condvar::new(),
            next_seq: AtomicU64::new(1),
        });
        let worker = Arc::clone(&scheduler);
        let spawned = thread::Builder::new()
            .name("it-ui-timer".to_string())
            .spawn(move || worker.run_loop());
        if spawned.is_ok() {
            #[cfg(test)]
            TIMER_THREAD_SPAWNS.fetch_add(1, AtomicOrdering::Relaxed);
            Some(scheduler)
        } else {
            None
        }
    }

    fn schedule(&self, duration: Duration, shared: Arc<Mutex<TimerShared>>) {
        let deadline = Instant::now() + duration;
        let seq = self.next_seq.fetch_add(1, AtomicOrdering::Relaxed);
        let notify = {
            let mut heap = match self.queue.lock() {
                Ok(guard) => guard,
                Err(_) => return,
            };
            let is_earlier = heap.peek().is_none_or(|top| deadline < top.0.deadline);
            heap.push(Reverse(PendingTimer {
                deadline,
                seq,
                shared,
            }));
            is_earlier
        };
        if notify {
            self.wake_cv.notify_one();
        }
    }

    fn run_loop(&self) {
        let mut expired = Vec::new();
        loop {
            expired.clear();
            {
                let mut heap = match self.queue.lock() {
                    Ok(guard) => guard,
                    Err(_) => return,
                };
                loop {
                    prune_inactive_top(&mut heap);
                    let Some(top) = heap.peek() else {
                        heap = match self.wake_cv.wait(heap) {
                            Ok(guard) => guard,
                            Err(_) => return,
                        };
                        continue;
                    };
                    let now = Instant::now();
                    if top.0.deadline <= now {
                        while let Some(Reverse(entry)) = heap.peek() {
                            if entry.deadline > now {
                                break;
                            }
                            if let Some(Reverse(due)) = heap.pop() {
                                expired.push(due.shared);
                            }
                        }
                        break;
                    }
                    let wait_for = top.0.deadline.saturating_duration_since(now);
                    heap = match self.wake_cv.wait_timeout(heap, wait_for) {
                        Ok((guard, _)) => guard,
                        Err(_) => return,
                    };
                }
            }
            for shared in expired.drain(..) {
                let waker = match shared.lock() {
                    Ok(mut st) if !st.cancelled && !st.done => {
                        st.done = true;
                        st.waker.take()
                    }
                    _ => None,
                };
                if let Some(w) = waker {
                    w.wake();
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn prune_inactive_top(heap: &mut BinaryHeap<Reverse<PendingTimer>>) {
    while let Some(Reverse(entry)) = heap.peek() {
        let inactive = match entry.shared.lock() {
            Ok(st) => st.cancelled || st.done,
            Err(_) => true,
        };
        if inactive {
            let _ = heap.pop();
        } else {
            break;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct SleepFuture {
    state: Arc<Mutex<TimerShared>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Future for SleepFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let Ok(mut guard) = self.state.lock() else {
            return Poll::Ready(());
        };
        if guard.done {
            Poll::Ready(())
        } else {
            let same = guard
                .waker
                .as_ref()
                .is_some_and(|prev| prev.will_wake(cx.waker()));
            if !same {
                guard.waker = Some(cx.waker().clone());
            }
            Poll::Pending
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for SleepFuture {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.state.lock() {
            guard.cancelled = true;
            guard.waker = None;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn std_sleep_ms(ms: u32) {
    let Some(scheduler) = TimerScheduler::global() else {
        return;
    };
    let state = Arc::new(Mutex::new(TimerShared {
        done: false,
        cancelled: false,
        waker: None,
    }));
    scheduler.schedule(Duration::from_millis(u64::from(ms)), Arc::clone(&state));
    SleepFuture { state }.await;
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::task::Wake;

    struct NotifyWaker {
        label: &'static str,
        tx: mpsc::Sender<&'static str>,
    }

    impl Wake for NotifyWaker {
        fn wake(self: Arc<Self>) {
            let _ = self.tx.send(self.label);
        }
    }

    fn make_waker(label: &'static str, tx: mpsc::Sender<&'static str>) -> Waker {
        Waker::from(Arc::new(NotifyWaker { label, tx }))
    }

    fn spawn_future(ms: u32) -> SleepFuture {
        let state = Arc::new(Mutex::new(TimerShared {
            done: false,
            cancelled: false,
            waker: None,
        }));
        if let Some(scheduler) = TimerScheduler::global() {
            scheduler.schedule(Duration::from_millis(u64::from(ms)), Arc::clone(&state));
        }
        SleepFuture { state }
    }

    #[test]
    fn sleep_ms_zero_resolves_immediately_without_spawning_thread() {
        let before = TIMER_THREAD_SPAWNS.load(AtomicOrdering::Relaxed);
        let (tx, _rx) = mpsc::channel();
        let waker = make_waker("zero", tx);
        let mut cx = Context::from_waker(&waker);
        let mut fut = std::pin::pin!(sleep_ms(0));
        assert!(fut.as_mut().poll(&mut cx).is_ready());
        assert_eq!(TIMER_THREAD_SPAWNS.load(AtomicOrdering::Relaxed), before);
    }

    #[test]
    fn shared_scheduler_orders_deadlines_and_reuses_single_thread() {
        let (tx, rx) = mpsc::channel();
        let mut f_long = Box::pin(spawn_future(120));
        let mut f_short = Box::pin(spawn_future(20));
        let mut f_mid = Box::pin(spawn_future(65));

        let w_long = make_waker("long", tx.clone());
        let w_short = make_waker("short", tx.clone());
        let w_mid = make_waker("mid", tx);
        assert!(
            f_long
                .as_mut()
                .poll(&mut Context::from_waker(&w_long))
                .is_pending()
        );
        assert!(
            f_short
                .as_mut()
                .poll(&mut Context::from_waker(&w_short))
                .is_pending()
        );
        assert!(
            f_mid
                .as_mut()
                .poll(&mut Context::from_waker(&w_mid))
                .is_pending()
        );

        let mut order = Vec::with_capacity(3);
        for _ in 0..3 {
            let recv = rx.recv_timeout(Duration::from_secs(2));
            assert!(recv.is_ok(), "timer wake");
            if let Ok(label) = recv {
                order.push(label);
            }
        }
        assert_eq!(order, vec!["short", "mid", "long"]);
        assert_eq!(TIMER_THREAD_SPAWNS.load(AtomicOrdering::Relaxed), 1);

        assert!(
            f_short
                .as_mut()
                .poll(&mut Context::from_waker(&w_short))
                .is_ready()
        );
        assert!(
            f_mid
                .as_mut()
                .poll(&mut Context::from_waker(&w_mid))
                .is_ready()
        );
        assert!(
            f_long
                .as_mut()
                .poll(&mut Context::from_waker(&w_long))
                .is_ready()
        );
    }

    #[test]
    fn dropped_sleep_cancels_cleanly_without_blocking_next_timer() {
        let (tx, rx) = mpsc::channel();
        let mut cancelled = Box::pin(spawn_future(15));
        let w_cancel = make_waker("cancelled", tx.clone());
        assert!(
            cancelled
                .as_mut()
                .poll(&mut Context::from_waker(&w_cancel))
                .is_pending()
        );
        drop(cancelled);

        let mut live = Box::pin(spawn_future(35));
        let w_live = make_waker("live", tx);
        assert!(
            live.as_mut()
                .poll(&mut Context::from_waker(&w_live))
                .is_pending()
        );
        let first = rx.recv_timeout(Duration::from_secs(2));
        assert_eq!(first, Ok("live"));
        assert_eq!(TIMER_THREAD_SPAWNS.load(AtomicOrdering::Relaxed), 1);
    }
}
