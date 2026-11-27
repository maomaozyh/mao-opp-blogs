use crate::once_cell::OnceCell;
use crate::{print, println, task::interrupt_wake};
use core::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};
use crossbeam_queue::ArrayQueue;
use futures_util::task::AtomicWaker;
use pc_keyboard::{layouts, DecodedKey, HandleControl, Keyboard, ScancodeSet1};

static WAKER: AtomicWaker = AtomicWaker::new();
static SCANCODE_QUEUE: OnceCell<ArrayQueue<u8>> = OnceCell::new();

pub fn init() {
    SCANCODE_QUEUE.init(|| ArrayQueue::new(100));
}

/// Called by the keyboard interrupt handler
///
/// Must not block (including spinlocks).
pub(crate) fn keyboard_scancode(scancode: u8) {
    let scancode_queue = SCANCODE_QUEUE
        .get()
        .expect("scancode queue not initialized");
    if scancode_queue.push(scancode).is_err() {
        println!("WARNING: dropping keyboard input");
    }
    if let Some(waker) = WAKER.take() {
        interrupt_wake(waker);
    }
}

fn next_scancode() -> impl Future<Output = u8> {
    NextScancode
}

struct NextScancode;

impl Future for NextScancode {
    type Output = u8;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<u8> {
        let scancodes = SCANCODE_QUEUE
            .get()
            .expect("scancode queue not initialized");
        // fast path
        if let Some(scancode) = scancodes.pop() {
            return Poll::Ready(scancode);
        }

        WAKER.register(&cx.waker());
        match scancodes.pop() {
            Some(scancode) => Poll::Ready(scancode),
            None => Poll::Pending,
        }
    }
}

pub async fn keyboard_task() {
    let mut keyboard = Keyboard::new(ScancodeSet1::new(), layouts::Us104Key, HandleControl::Ignore);

    loop {
        if let Ok(Some(key_event)) = keyboard.add_byte(next_scancode().await) {
            if let Some(key) = keyboard.process_keyevent(key_event) {
                match key {
                    DecodedKey::Unicode(character) => print!("{}", character),
                    DecodedKey::RawKey(key) => print!("{:?}", key),
                }
            }
        }
    }
}
