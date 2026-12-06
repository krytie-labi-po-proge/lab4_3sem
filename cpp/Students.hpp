#pragma once

#include <sstream>
#include <fstream>
#include <vector>
#include <thread>
#include "Primitives.hpp"

struct Student{
	std::string fio;
	int course;
	int debts;
};

std::vector<std::string_view> FindExpelled(std::vector<Student>& students, int minCourse){
	std::vector<std::string_view> out;

	for (size_t i = 0; i < students.size(); i++){
		if (students[i].course > minCourse && students[i].debts > 3){
			out.emplace_back(students[i].fio);
		}
	}

	return out;
}

std::vector<std::string_view> FindExpelledParallel(std::vector<Student>& students, int minCourse, int numThreads){
	if (numThreads > students.size())
		throw std::runtime_error("Количество потоков не может быть больше количества студентов");

	size_t chunk = students.size() / numThreads;
	size_t frac = students.size() % numThreads;
	size_t found = 0;
	size_t start = 0;

	std::vector<std::thread> threads;
	std::vector<std::string_view> out;
	std::vector<std::vector<std::string_view>> tempV(numThreads);

	threads.reserve(numThreads);

	for (size_t i = 0; i < numThreads; i++){
		size_t chunkSize = chunk + ((i < frac) ? 1 : 0);
		size_t end = start + chunkSize;

		threads.emplace_back([&, i, start, end]() {
			std::vector<std::string_view> local;
			for (size_t j = start; j < end; j++){
				if (students[j].course > minCourse && students[j].debts > 3)
					local.emplace_back(students[j].fio);
			}
			tempV[i] = std::move(local);
		});

		start = end;
	}

	for (std::thread& t: threads){
		t.join();
	}

	for (std::vector<std::string_view>& v: tempV)
		found += v.size();

	out.reserve(found);

	for (std::vector<std::string_view>& v: tempV)
		out.insert(out.end(), v.begin(), v.end());

	return out;
}

std::vector<Student> ReadStudents(const std::string& filename) {
    std::ifstream file(filename);
    if (!file.is_open())
        throw std::runtime_error("Не удалось открыть файл: " + filename);

    std::vector<Student> students;
    std::string line;

    while (std::getline(file, line)) {
        if (line.empty()) {
            continue;
        }

        std::istringstream iss(line);
        std::string fullName, courseStr, debtsStr;

        if (std::getline(iss, fullName, ';') &&
            std::getline(iss, courseStr, ';') &&
            std::getline(iss, debtsStr)) {
            students.push_back({
                std::move(fullName),
                std::stoi(courseStr),
                std::stoi(debtsStr)
            });
        }
    }

    return students;
}

template <typename F>
void MeasureStudents(const std::string& name, F&& func) {
	auto start = std::chrono::steady_clock::now();
	std::vector<std::string_view> students = func();
	auto end = std::chrono::steady_clock::now();

	double ms = std::chrono::duration<double, std::milli>(end-start).count();

	std::cout << std::setw(12) << name << ": " << std::setprecision(5) << ms << " ms" << " | Результаты:\n";

	for (std::string_view& s: students)
		std::cout << s << "; ";
	std::cout << std::endl;
}

void StudentsBenchmark(std::vector<Student> students, int numThreads, int minCourse) {
	MeasureStudents("Non-Parallel", [&]() { return FindExpelled(students, minCourse); });
	MeasureStudents("Parallel", [&](){ return FindExpelledParallel(students, minCourse, numThreads); });
}

