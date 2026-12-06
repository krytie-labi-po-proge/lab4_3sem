#pragma once

#include <atomic>
#include <mutex>
#include <thread>
#include <condition_variable>

namespace primitives {
	class SpinLock{
		std::atomic_flag lockFlag{};

	public:
		void lock() {
			while (lockFlag.test_and_set(std::memory_order_acquire)) {
				while (lockFlag.test(std::memory_order_relaxed)) {}
			}
		}

		void unlock() {
			lockFlag.clear(std::memory_order_release);
		}
	};

	class SpinWaitBase{
		int count = 0;
	public:
		void spin_once() {
			if (count < 10) {}
			else if (count < 20) { std::this_thread::yield(); }
			else { std::this_thread::sleep_for(std::chrono::microseconds(1)); }
			count++;
		}

		void reset() {
			count = 0;
		}
	};

	class SpinWait{
		std::atomic_flag lockFlag{};
	public:
		void lock(){
			SpinWaitBase spinwait;
			while (lockFlag.test_and_set(std::memory_order_acquire)){
				spinwait.spin_once();
			}
		}

		void unlock(){
			lockFlag.clear(std::memory_order_release);
		}
	};

	class Monitor{
		std::mutex mtx;
		std::condition_variable cv;
		bool busy = false;
	public:
		void lock(){
			std::unique_lock<std::mutex> lock(mtx);
			cv.wait(lock, [this](){ return !busy; });
			busy = true;
		}

		void unlock() {
			{
				std::lock_guard<std::mutex> lock(mtx);
				busy = false;
			}	
			cv.notify_one();
		}
	};

	class Semaphore{
		std::binary_semaphore sem{1};
	public:
		void lock() { sem.acquire(); }
		void unlock() { sem.release(); }
	};
}
