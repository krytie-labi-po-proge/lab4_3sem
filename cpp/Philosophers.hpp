#include <semaphore>
#include <mutex>
#include <string>
#include <iostream>
#include <chrono>
#include <deque>
#include <random>
#include <atomic>
#include <thread>

class Table {
	void Log(size_t id, const std::string& msg){
		std::lock_guard<std::mutex> lock(logMutex);
		auto ms = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - startTime).count();
		std::cout << "[" << ms << " ms] Философ " << id << " " << msg << "(за столом " << pCount << " философов)" << std::endl;
	}

	std::deque<std::mutex> forks;
	std::counting_semaphore<> sem;
	std::mutex logMutex;
	std::chrono::steady_clock::time_point startTime;
	std::atomic_int pCount{0};

public:
	Table(int count): 
		forks(count < 2 ? throw std::runtime_error("Философов должно быть не менее 2") : count), 
		sem(count -1), 
		startTime(std::chrono::steady_clock::now()) {}

	void Live(size_t id, const std::atomic_bool& stop){
		std::mt19937 gen(std::random_device{}());
		std::uniform_int_distribution<int> delay(50, 150);

		size_t left = id;
		size_t right = (id+1) % forks.size();

		while (!stop) {
			Log(id, "размышляет");
			std::this_thread::sleep_for(std::chrono::milliseconds(delay(gen)));
			if (stop) break;

			sem.acquire();
			{	
				pCount+=1;
				std::lock_guard<std::mutex> l(forks[left]);
				std::lock_guard<std::mutex> r(forks[right]);

				Log(id, "взял вилки " + std::to_string(left) + " и " + std::to_string(right));
				std::this_thread::sleep_for(std::chrono::milliseconds(delay(gen)));
				Log(id, "положил вилки " + std::to_string(left) + " и " + std::to_string(right));
			}
			pCount-=1;
			sem.release();
		}
	}
};

void PhilosophersBenchmark(int count, int duration){
	Table table(count);
	std::atomic_bool stop{false};
	std::vector<std::thread> philosophers;

	for (size_t i = 0; i < count; i++)
		philosophers.emplace_back(&Table::Live, &table, i, std::cref(stop));
	std::this_thread::sleep_for(std::chrono::seconds(duration));
	stop = true;

	for (std::thread& p: philosophers)
		p.join();
}
