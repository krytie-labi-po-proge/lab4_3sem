use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use crate::primitives::CountingSemaphore;
use crate::race::random_range;

pub struct Table {
    forks: Vec<Mutex<()>>,
    sem: CountingSemaphore,
    log_mutex: Mutex<()>,
    start_time: Instant,
    p_count: AtomicUsize,
}

impl Table {
    pub fn new(count: usize) -> Result<Self, String> {
        if count < 2 {
            return Err("Философов должно быть не менее 2".to_string());
        }

        let forks = (0..count).map(|_| Mutex::new(())).collect();
        Ok(Self {
            forks,
            sem: CountingSemaphore::new(count - 1),
            log_mutex: Mutex::new(()),
            start_time: Instant::now(),
            p_count: AtomicUsize::new(0),
        })
    }

    fn log(&self, id: usize, msg: &str) {
        let _lock = self.log_mutex.lock().unwrap();
        let ms = self.start_time.elapsed().as_millis();
        println!(
            "[{} ms] Философ {} {} (за столом {} философов)",
            ms,
            id,
            msg,
            self.p_count.load(Ordering::Relaxed)
        );
    }

    pub fn live(&self, id: usize, stop: &AtomicBool) {
        let left = id;
        let right = (id + 1) % self.forks.len();

        while !stop.load(Ordering::Relaxed) {
            self.log(id, "размышляет");
            thread::sleep(Duration::from_millis(random_range(50, 150)));
            if stop.load(Ordering::Relaxed) {
                break;
            }

            self.sem.acquire();
            {
                self.p_count.fetch_add(1, Ordering::Relaxed);
                let _l = self.forks[left].lock().unwrap();
                let _r = self.forks[right].lock().unwrap();

                self.log(id, &format!("взял вилки {} и {}", left, right));
                thread::sleep(Duration::from_millis(random_range(50, 150)));
                self.log(id, &format!("положил вилки {} и {}", left, right));
            }
            self.p_count.fetch_sub(1, Ordering::Relaxed);
            self.sem.release();
        }
    }
}

pub fn philosophers_benchmark(count: usize, duration: u64) -> Result<(), String> {
    let table = Table::new(count)?;
    let stop = AtomicBool::new(false);

    thread::scope(|s| {
        for i in 0..count {
            let table = &table;
            let stop = &stop;
            s.spawn(move || table.live(i, stop));
        }

        thread::sleep(Duration::from_secs(duration));
        stop.store(true, Ordering::Relaxed);
    });

    Ok(())
}
