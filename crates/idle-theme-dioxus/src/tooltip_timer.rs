//! Zero-dependency async millisecond sleep helper for optional tooltip delays.

/// Sleeps for `ms` milliseconds on non-WASM targets without pulling in external async runtimes.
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

#[cfg(not(target_arch = "wasm32"))]
async fn std_sleep_ms(ms: u32) {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll, Waker};
    use std::thread;
    use std::time::Duration;

    struct TimerState {
        done: bool,
        waker: Option<Waker>,
    }

    struct SleepFuture {
        state: Arc<Mutex<TimerState>>,
    }

    impl Future for SleepFuture {
        type Output = ();

        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let Ok(mut guard) = self.state.lock() else {
                return Poll::Ready(());
            };
            if guard.done {
                Poll::Ready(())
            } else {
                guard.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }

    let state = Arc::new(Mutex::new(TimerState {
        done: false,
        waker: None,
    }));
    let worker_state = Arc::clone(&state);
    let spawned = thread::Builder::new().spawn(move || {
        thread::sleep(Duration::from_millis(u64::from(ms)));
        let waker = if let Ok(mut guard) = worker_state.lock() {
            guard.done = true;
            guard.waker.take()
        } else {
            None
        };
        if let Some(w) = waker {
            w.wake();
        }
    });
    if spawned.is_ok() {
        SleepFuture { state }.await;
    }
}
