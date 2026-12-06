use std::sync::Mutex;

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use lab4_concurrency::primitives::{Monitor, Semaphore, SpinLock, SpinWait};
use lab4_concurrency::race::{barrier_race, lock_type_race, RaceBuffer};

fn bench_primitives(c: &mut Criterion) {
    let mut group = c.benchmark_group("primitives_race");

    for &(threads, iters) in &[(4usize, 1000usize), (8, 1000)] {
        let param = format!("{}t_{}i", threads, iters);

        group.bench_with_input(BenchmarkId::new("Mutex", &param), &param, |b, _| {
            b.iter(|| black_box(lock_type_race::<Mutex<RaceBuffer>>(threads, iters)));
        });

        group.bench_with_input(BenchmarkId::new("Semaphore", &param), &param, |b, _| {
            b.iter(|| black_box(lock_type_race::<Semaphore<RaceBuffer>>(threads, iters)));
        });

        group.bench_with_input(BenchmarkId::new("SpinLock", &param), &param, |b, _| {
            b.iter(|| black_box(lock_type_race::<SpinLock<RaceBuffer>>(threads, iters)));
        });

        group.bench_with_input(BenchmarkId::new("SpinWait", &param), &param, |b, _| {
            b.iter(|| black_box(lock_type_race::<SpinWait<RaceBuffer>>(threads, iters)));
        });

        group.bench_with_input(BenchmarkId::new("Monitor", &param), &param, |b, _| {
            b.iter(|| black_box(lock_type_race::<Monitor<RaceBuffer>>(threads, iters)));
        });

        group.bench_with_input(BenchmarkId::new("Barrier", &param), &param, |b, _| {
            b.iter(|| black_box(barrier_race(threads, iters)));
        });
    }

    group.finish();
}

criterion_group!(benches, bench_primitives);
criterion_main!(benches);
