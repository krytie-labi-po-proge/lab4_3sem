use std::cell::Cell;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::sync::{Barrier, Mutex};
use std::thread;
use std::time::Instant;

use crate::primitives::{Lockable, Monitor, Semaphore, SpinLock, SpinWait};

pub type RaceBuffer = (Vec<u8>, usize);

thread_local! {
    static RNG_STATE: Cell<u64> = Cell::new({
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u64(0x9e37_79b9_7f4a_7c15);
        let seed = hasher.finish();
        if seed == 0 { 0xdead_beef_cafe_babe } else { seed }
    });
}

pub(crate) fn random_range(min: u64, max_inclusive: u64) -> u64 {
    let val = RNG_STATE.with(|state| {
        let mut x = state.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        state.set(x);
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    });
    min + (val % (max_inclusive - min + 1))
}

pub fn random_char() -> u8 {
    random_range(33, 126) as u8
}

fn race<F>(num_threads: usize, work: F) -> Vec<usize>
where
    F: Fn(usize) + Sync,
{
    let start = Barrier::new(num_threads);
    let finish_place = AtomicUsize::new(0);
    let finish_order: Vec<AtomicUsize> = (0..num_threads).map(|_| AtomicUsize::new(0)).collect();

    thread::scope(|s| {
        for id in 0..num_threads {
            let start = &start;
            let finish_place = &finish_place;
            let finish_order = &finish_order;
            let work = &work;

            s.spawn(move || {
                start.wait();
                work(id);
                let place = finish_place.fetch_add(1, Ordering::Relaxed);
                finish_order[place].store(id, Ordering::Relaxed);
            });
        }
    });

    finish_order
        .into_iter()
        .map(|slot| slot.load(Ordering::Relaxed))
        .collect()
}

pub fn lock_type_race<L: Lockable<RaceBuffer>>(
    num_threads: usize,
    iterations: usize,
) -> Vec<usize> {
    let shared = L::new((vec![b' '; num_threads * iterations], 0));

    race(num_threads, |_id| {
        for _ in 0..iterations {
            let c = random_char();
            shared.with_lock(|(buffer, pos)| {
                buffer[*pos] = c;
                *pos += 1;
            });
        }
    })
}

pub fn barrier_race(num_threads: usize, iterations: usize) -> Vec<usize> {
    let barrier = Barrier::new(num_threads);
    let buffer: Vec<AtomicU8> = (0..num_threads * iterations)
        .map(|_| AtomicU8::new(b' '))
        .collect();

    race(num_threads, |id| {
        for i in 0..iterations {
            let c = random_char();
            buffer[i * num_threads + id].store(c, Ordering::Relaxed);
            barrier.wait();
        }
    })
}

fn measure_race<F: FnOnce() -> Vec<usize>>(name: &str, func: F) {
    let start = Instant::now();
    let order = func();
    let ms = start.elapsed().as_secs_f64() * 1000.0;

    println!(
        "{:>12}: {:.5} ms | Победитель: Поток {}",
        name, ms, order[0]
    );
}

pub fn primitives_benchmark(num_threads: usize, iterations: usize) {
    measure_race("Mutex", || {
        lock_type_race::<Mutex<RaceBuffer>>(num_threads, iterations)
    });
    measure_race("Semaphore", || {
        lock_type_race::<Semaphore<RaceBuffer>>(num_threads, iterations)
    });
    measure_race("SpinLock", || {
        lock_type_race::<SpinLock<RaceBuffer>>(num_threads, iterations)
    });
    measure_race("SpinWait", || {
        lock_type_race::<SpinWait<RaceBuffer>>(num_threads, iterations)
    });
    measure_race("Monitor", || {
        lock_type_race::<Monitor<RaceBuffer>>(num_threads, iterations)
    });
    measure_race("Barrier", || barrier_race(num_threads, iterations));
}
