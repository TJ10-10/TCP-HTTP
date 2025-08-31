use futures::task::{ArcWake, waker};
use std::{
    collections::VecDeque,
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll},
};

struct Task {
    fut: Mutex<Pin<Box<dyn Future<Output = ()> + Send>>>,
}

impl Task {
    fn new<F>(future: F) -> Self
    where
        F: Future<Output = ()> + Send + 'static,
    {
        Task {
            fut: Mutex::new(Box::pin(future)),
        }
    }
}

impl ArcWake for Task {
    fn wake_by_ref(arc_self: &Arc<Self>) {
        // let waker = futures::task::waker(self.clone());
        // let mut guard = self.waker.lock().unwrap();
        // *guard = Some(waker);
        println!("wake_by_ref called (no-op)");
    }
}

// ==== Executor ====
pub struct Executor {
    tasks: VecDeque<Arc<Task>>,
}

impl Executor {
    pub fn new() -> Self {
        Executor {
            tasks: VecDeque::new(),
        }
    }

    pub fn spawn<F>(&mut self, fut: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let task = Arc::new(Task::new(fut));
        self.tasks.push_back(task);
    }

    pub fn run(&mut self) {
        while let Some(task) = self.tasks.pop_front() {
            let waker = waker(task.clone());
            let mut cx = Context::from_waker(&waker);

            let mut fut_slot = task.fut.lock().unwrap();
            match fut_slot.as_mut().poll(&mut cx) {
                Poll::Pending => {
                    self.tasks.push_back(task.clone());
                }
                Poll::Ready(()) => {
                    //
                }
            }
        }
    }
}
