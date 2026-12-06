#include <iostream>
#include <iomanip>
#include "Race.hpp"
#include "Students.hpp"
#include "Philosophers.hpp"

int main(int argc, char* argv[]){
	int type = -1;
	int numThreads = -1;
	int minCourse = -1;
	int seconds = -1;
	size_t iterations = -1;
	std::string filename;
	
	try{
		for (size_t i = 0; i < argc; i++) {
			if (i >= argc-1)
				break;

			std::string arg(argv[i]);

			if (arg == "--type"){
				std::string typeString(argv[i+1]);
				if (typeString == "primitives"){
					if (argc < 7)
						throw std::runtime_error("Должны быть аргументы --numThreads и --iterations");

					type = 0;
				}
				else if (typeString == "students"){
					if (argc < 9)
						throw std::runtime_error("Должны быть аргументы --numThreads, --minCourse и --filename");

					type = 1;
				}
				else if (typeString == "philosophers"){
					if (argc < 7)
						throw std::runtime_error("Должны быть аргументы --numThreads и --seconds");
					type = 2;
				}
			} else if (arg == "--numThreads"){
				numThreads = std::stoi(argv[i+1]);

				if (numThreads <= 0)
					throw std::runtime_error("Количество потоков не может быть меньше 1");
			}
			else if (arg == "--iterations"){
				iterations = std::stoi(argv[i+1]);
				
				if (iterations <= 0)
					throw std::runtime_error("Количество итераций не может быть меньше 1");
			}
			else if (arg == "--minCourse"){
				minCourse = std::stoi(argv[i+1]);
				
				if (minCourse < 0)
					throw std::runtime_error("Минимальный курс не может быть меньше 0");
			}
			else if (arg == "--filename"){
				filename = argv[i+1];
				
				if (filename.empty())
					throw std::runtime_error("Имя файла не может быть пустым");
			}
			else if (arg == "--seconds"){
				seconds = std::stoi(argv[i+1]);
				
				if (seconds < 1)
					throw std::runtime_error("Количество секунд не может быть меньше 1");
			}
		}

		switch(type){
		case 0: {
					if (numThreads != -1 && iterations != -1)
						PrimitivesBenchmark(numThreads, iterations); break;
				}
		case 1: {
					if (!filename.empty() && numThreads != -1 && minCourse != -1)
						StudentsBenchmark(ReadStudents(filename), numThreads, minCourse); break;
				}
		case 2: {
					if (numThreads != -1 && seconds != -1)
						PhilosophersBenchmark(numThreads, seconds); break;
				}
		default: throw std::runtime_error("Не указан --type (primitives, students или philosophers)"); break;
		}
	} catch (std::runtime_error& e){
		std::cerr << "Ошибка: " << e.what() << std::endl;
	}

	return 0;
}
