//! Wake a sleeping SDL loop with typed Rust values, coalescing a burst into one user event.
use sdl2::{
    event::{Event, EventSender},
    EventSubsystem,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex, Weak},
};

struct Queue<T> {
    values: VecDeque<T>,
    wake: EventSender,
    id: u32,
    closed: bool,
}
/// Worker-side handle for sending results to the window thread. Sending fails after the loop closes.
pub struct UiSender<T>(Weak<Mutex<Queue<T>>>);
impl<T> Clone for UiSender<T> {
    /// Share the same UI inbox with another producer.
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T: Send> UiSender<T> {
    /// Run one named, detached OS thread and send its return value through the UI inbox.
    /// Returns a launch error immediately. Window closure or an SDL wake failure discards the result.
    /// Use [`Self::send`] directly when the producer needs to recover an undelivered value.
    /// Use a result or an application message enum as `T` to deliver worker errors to the model.
    pub fn run_task(
        &self,
        name: &str,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<(), String>
    where
        T: 'static,
    {
        if name.contains('\0') {
            return Err("worker name contains a null character".into());
        }
        if self
            .0
            .upgrade()
            .is_none_or(|q| q.lock().expect("UI inbox mutex poisoned").closed)
        {
            return Err("UI inbox is closed".into());
        }
        let sender = self.clone();
        std::thread::Builder::new()
            .name(name.into())
            .spawn(move || {
                let _ = sender.send(work());
            })
            .map(|_| ())
            .map_err(|e| format!("could not start worker '{name}': {e}"))
    }

    /// Queue a value and wake SDL once. A closed window or failed SDL wake returns the unsent value.
    pub fn send(&self, value: T) -> Result<(), T> {
        let Some(owner) = self.0.upgrade() else {
            return Err(value);
        };
        let mut q = owner.lock().expect("UI inbox mutex poisoned");
        if q.closed {
            return Err(value);
        }
        if q.values.is_empty()
            && q.wake
                .push_event(Event::User {
                    timestamp: 0,
                    window_id: 0,
                    type_: q.id,
                    code: 0,
                    data1: std::ptr::null_mut(),
                    data2: std::ptr::null_mut(),
                })
                .is_err()
        {
            return Err(value);
        }
        q.values.push_back(value);
        Ok(())
    }
}

pub(crate) struct Inbox<T> {
    queue: Arc<Mutex<Queue<T>>>,
    id: u32,
    _events: EventSubsystem,
}
impl<T> Drop for Inbox<T> {
    /// Prevent a producer racing shutdown from posting into a retired SDL queue.
    fn drop(&mut self) {
        self.queue.lock().expect("UI inbox mutex poisoned").closed = true;
    }
}
impl<T> Inbox<T> {
    /// Reserve a distinct empty-payload SDL wake event for this window lifetime.
    pub fn open(events: EventSubsystem) -> Result<Self, String> {
        // SDL allocates the ID; neither pointer in our user event ever carries application data.
        let id = unsafe { events.register_event()? };
        Ok(Self {
            queue: Arc::new(Mutex::new(Queue {
                values: VecDeque::new(),
                wake: events.event_sender(),
                id,
                closed: false,
            })),
            id,
            _events: events,
        })
    }
    /// Give the worker a non-owning channel that closes with the host.
    pub fn sender(&self) -> UiSender<T> {
        UiSender(Arc::downgrade(&self.queue))
    }
    /// Drain just this inbox's wake event, outside the mutex while invoking application code.
    pub fn receive(&self, event: &Event) -> Option<VecDeque<T>> {
        matches!(event,Event::User{type_,..} if *type_==self.id).then(|| {
            std::mem::take(&mut self.queue.lock().expect("UI inbox mutex poisoned").values)
        })
    }
}
