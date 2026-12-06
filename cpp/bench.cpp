#include <benchmark/benchmark.h>
#include <iomanip>
#include "Race.hpp"

template <typename LockType>
static void BM_LockRace(benchmark::State& state) {
	int threads = static_cast<int>(state.range(0));
	size_t iters = static_cast<size_t>(state.range(1));

	for (auto _ : state) {
		auto order = LockTypeRace<LockType>(threads, iters);
		benchmark::DoNotOptimize(order);
	}
}

static void BM_BarrierRace(benchmark::State& state) {
	int threads = static_cast<int>(state.range(0));
	size_t iters = static_cast<size_t>(state.range(1));

	for (auto _ : state) {
		auto order = BarrierRace(threads, iters);
		benchmark::DoNotOptimize(order);
	}
}

BENCHMARK_TEMPLATE(BM_LockRace, std::mutex)->Args({4, 1000})->Args({8, 1000})->UseRealTime();
BENCHMARK_TEMPLATE(BM_LockRace, primitives::Semaphore)->Args({4, 1000})->Args({8, 1000})->UseRealTime();
BENCHMARK_TEMPLATE(BM_LockRace, primitives::SpinLock)->Args({4, 1000})->Args({8, 1000})->UseRealTime();
BENCHMARK_TEMPLATE(BM_LockRace, primitives::SpinWait)->Args({4, 1000})->Args({8, 1000})->UseRealTime();
BENCHMARK_TEMPLATE(BM_LockRace, primitives::Monitor)->Args({4, 1000})->Args({8, 1000})->UseRealTime();
BENCHMARK(BM_BarrierRace)->Args({4, 1000})->Args({8, 1000})->UseRealTime();

BENCHMARK_MAIN();
