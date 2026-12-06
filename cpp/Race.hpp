#include <iostream>
#include <random>
#include <functional>
#include <latch>
#include <semaphore>
#include <barrier>
#include "Primitives.hpp"

using Func = std::function<void(int, std::string&, size_t&, int)>;

char RandomChar() {
	thread_local std::mt19937 gen(std::random_device{}());
	thread_local std::uniform_int_distribution<int> dist(33, 126);
	return static_cast<char>(dist(gen));
}

std::vector<int> Race(int numThreads, size_t iterations, Func func) {
	std::latch start(numThreads);
	std::string buffer(numThreads*iterations, ' ');
	std::vector<std::thread> threads;
	std::vector<int> finishOrder(numThreads);
	std::atomic<int> finishPlace{0};
	size_t pos = 0;

	threads.reserve(numThreads);

	for (size_t i = 0; i < numThreads; i++){
		threads.emplace_back([&, i](){
			int place = -1;
			
			start.arrive_and_wait();
			func(i, buffer, pos, iterations);

			place = finishPlace.fetch_add(1, std::memory_order_relaxed);
			finishOrder[place] = i;
		});
	}

	for (std::thread& t: threads) {
		t.join();
	}

	return finishOrder;
}

template <typename LockType>
std::vector<int> LockTypeRace(int numThreads, size_t iterations) {
	LockType locker;
	auto func = [&](int id, std::string& buffer, size_t& pos, int iters){
		for (size_t i = 0; i < iters; i++){
			char c = RandomChar();
			std::lock_guard<LockType> lock(locker);
			buffer[pos++] = c;
		}
	};

	return Race(numThreads, iterations, func);
}

std::vector<int> BarrierRace(int numThreads, size_t iterations) {
	std::barrier barrier(numThreads);
	auto func = [&](int id, std::string& buffer, size_t& pos, int iters){
		for (size_t i = 0; i < iters; i++) {
			char c = RandomChar();
			buffer[i*numThreads + id] = c;
			barrier.arrive_and_wait();
		}
	};

	return Race(numThreads, iterations, func);
}

template <typename F>
void MeasureRace(const std::string& name, F&& func){
	auto start = std::chrono::steady_clock::now();
	std::vector<int> order = func();
	auto end = std::chrono::steady_clock::now();

	double ms = std::chrono::duration<double, std::milli>(end-start).count();

	std::cout << std::setw(12) << name << ": " << std::setprecision(5) << ms << " ms" << " | Победитель: Поток " << order[0] << std::endl;
}

void PrimitivesBenchmark(int numThreads, size_t iterations) {
	MeasureRace("Mutex", [&](){ return LockTypeRace<std::mutex>(numThreads, iterations); });
	MeasureRace("Semaphore", [&](){ return LockTypeRace<primitives::Semaphore>(numThreads, iterations); });
	MeasureRace("SpinLock", [&](){ return LockTypeRace<primitives::SpinLock>(numThreads, iterations); });
	MeasureRace("SpinWait", [&](){ return LockTypeRace<primitives::SpinWait>(numThreads, iterations); });
	MeasureRace("Monitor", [&](){ return LockTypeRace<primitives::Monitor>(numThreads, iterations); });
	MeasureRace("Barrier", [&](){ return BarrierRace(numThreads, iterations); });
}

