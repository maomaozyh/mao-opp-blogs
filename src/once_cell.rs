//! 极简 no_std `OnceCell`：只支持「初始化一次 + 非阻塞读取」。
//!
//! 设计约束：中断处理器里不能拿自旋锁，所以读取路径只做一次
//! 原子 Acquire 读，零锁。初始化在开中断前的单线程环境调用，
//! 不处理并发初始化竞争。

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicBool, Ordering};

pub struct OnceCell<T> {
    initialized: AtomicBool,
    value: UnsafeCell<MaybeUninit<T>>,
}

// T: Sync 保证 &T 可跨中断/线程共享；写入只发生在单线程 init 阶段
unsafe impl<T: Sync> Sync for OnceCell<T> {}

impl<T> OnceCell<T> {
    pub const fn new() -> Self {
        OnceCell {
            initialized: AtomicBool::new(false),
            value: UnsafeCell::new(MaybeUninit::uninit()),
        }
    }

    /// 初始化（保证初始化完成前无人调用 `get`）
    pub fn init(&'static self, f: impl FnOnce() -> T) -> &'static T {
        if let Some(v) = self.get() {
            return v;
        }
        let value = f();
        unsafe { (*self.value.get()).write(value) };
        self.initialized.store(true, Ordering::Release);
        self.get().expect("once cell just initialized")
    }

    /// 非阻塞读取，未初始化返回 None（中断处理器安全）
    pub fn get(&'static self) -> Option<&'static T> {
        if self.initialized.load(Ordering::Acquire) {
            Some(unsafe { &*(*self.value.get()).as_ptr() })
        } else {
            None
        }
    }
}
