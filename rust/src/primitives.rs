use std::cell::UnsafeCell;
use std::hint;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

pub trait Lockable<T>: Sync {
    fn new(value: T) -> Self;
    fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R;
}

impl<T: Send> Lockable<T> for Mutex<T> {
    fn new(value: T) -> Self {
        Mutex::new(value)
    }

    fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut guard = self.lock().unwrap();
        f(&mut guard)
    }
}

struct SpinLockGuard<'a>(&'a AtomicBool);

impl Drop for SpinLockGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub struct SpinLock<T> {
    lock_flag: AtomicBool,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for SpinLock<T> {}
unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub fn new(value: T) -> Self {
        Self {
            lock_flag: AtomicBool::new(false),
            data: UnsafeCell::new(value),
        }
    }

    pub fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        while self.lock_flag.swap(true, Ordering::Acquire) {
            while self.lock_flag.load(Ordering::Relaxed) {
                hint::spin_loop();
            }
        }
        let _guard = SpinLockGuard(&self.lock_flag);
        let data = unsafe { &mut *self.data.get() };
        f(data)
    }
}

impl<T: Send> Lockable<T> for SpinLock<T> {
    fn new(value: T) -> Self {
        SpinLock::new(value)
    }

    fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        SpinLock::with_lock(self, f)
    }
}

struct SpinWaitBase {
    count: u32,
}

impl SpinWaitBase {
    fn new() -> Self {
        Self { count: 0 }
    }

    fn spin_once(&mut self) {
        if self.count < 10 {
            hint::spin_loop();
        } else if self.count < 20 {
            thread::yield_now();
        } else {
            thread::sleep(Duration::from_micros(1));
        }
        self.count = self.count.saturating_add(1);
    }
}

pub struct SpinWait<T> {
    lock_flag: AtomicBool,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for SpinWait<T> {}
unsafe impl<T: Send> Sync for SpinWait<T> {}

impl<T> SpinWait<T> {
    pub fn new(value: T) -> Self {
        Self {
            lock_flag: AtomicBool::new(false),
            data: UnsafeCell::new(value),
        }
    }

    pub fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        let mut spinwait = SpinWaitBase::new();
        while self.lock_flag.swap(true, Ordering::Acquire) {
            spinwait.spin_once();
        }
        let _guard = SpinLockGuard(&self.lock_flag);
        let data = unsafe { &mut *self.data.get() };
        f(data)
    }
}

impl<T: Send> Lockable<T> for SpinWait<T> {
    fn new(value: T) -> Self {
        SpinWait::new(value)
    }

    fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        SpinWait::with_lock(self, f)
    }
}

struct MonitorGuard<'a> {
    busy: &'a Mutex<bool>,
    cv: &'a Condvar,
}

impl Drop for MonitorGuard<'_> {
    fn drop(&mut self) {
        {
            let mut guard = self.busy.lock().unwrap();
            *guard = false;
        }
        self.cv.notify_one();
    }
}

pub struct Monitor<T> {
    busy: Mutex<bool>,
    cv: Condvar,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for Monitor<T> {}
unsafe impl<T: Send> Sync for Monitor<T> {}

impl<T> Monitor<T> {
    pub fn new(value: T) -> Self {
        Self {
            busy: Mutex::new(false),
            cv: Condvar::new(),
            data: UnsafeCell::new(value),
        }
    }

    pub fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        {
            let mut guard = self.busy.lock().unwrap();
            while *guard {
                guard = self.cv.wait(guard).unwrap();
            }
            *guard = true;
        }
        let _guard = MonitorGuard {
            busy: &self.busy,
            cv: &self.cv,
        };
        let data = unsafe { &mut *self.data.get() };
        f(data)
    }
}

impl<T: Send> Lockable<T> for Monitor<T> {
    fn new(value: T) -> Self {
        Monitor::new(value)
    }

    fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        Monitor::with_lock(self, f)
    }
}

pub struct CountingSemaphore {
    count: Mutex<usize>,
    cv: Condvar,
}

impl CountingSemaphore {
    pub fn new(initial: usize) -> Self {
        Self {
            count: Mutex::new(initial),
            cv: Condvar::new(),
        }
    }

    pub fn acquire(&self) {
        let mut guard = self.count.lock().unwrap();
        while *guard == 0 {
            guard = self.cv.wait(guard).unwrap();
        }
        *guard -= 1;
    }

    pub fn release(&self) {
        {
            let mut guard = self.count.lock().unwrap();
            *guard += 1;
        }
        self.cv.notify_one();
    }
}

struct SemaphoreGuard<'a>(&'a CountingSemaphore);

impl Drop for SemaphoreGuard<'_> {
    fn drop(&mut self) {
        self.0.release();
    }
}

pub struct Semaphore<T> {
    sem: CountingSemaphore,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Send for Semaphore<T> {}
unsafe impl<T: Send> Sync for Semaphore<T> {}

impl<T> Semaphore<T> {
    pub fn new(value: T) -> Self {
        Self {
            sem: CountingSemaphore::new(1),
            data: UnsafeCell::new(value),
        }
    }

    pub fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        self.sem.acquire();
        let _guard = SemaphoreGuard(&self.sem);
        let data = unsafe { &mut *self.data.get() };
        f(data)
    }
}

impl<T: Send> Lockable<T> for Semaphore<T> {
    fn new(value: T) -> Self {
        Semaphore::new(value)
    }

    fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        Semaphore::with_lock(self, f)
    }
}
