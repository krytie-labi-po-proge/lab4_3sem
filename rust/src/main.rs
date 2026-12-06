use std::env;
use std::process::ExitCode;

use lab4::philosophers::philosophers_benchmark;
use lab4::race::primitives_benchmark;
use lab4::students::{read_students, students_benchmark};

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();

    let mut run_type: Option<String> = None;
    let mut num_threads: Option<usize> = None;
    let mut iterations: Option<usize> = None;
    let mut min_course: Option<i32> = None;
    let mut filename: Option<String> = None;
    let mut seconds: Option<u64> = None;

    let mut i = 1;
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--type" => {
                let type_str = &args[i + 1];
                match type_str.as_str() {
                    "primitives" if args.len() < 7 => {
                        return Err("Должны быть аргументы --numThreads и --iterations".to_string());
                    }
                    "students" if args.len() < 9 => {
                        return Err(
                            "Должны быть аргументы --numThreads, --minCourse и --filename"
                                .to_string(),
                        );
                    }
                    "philosophers" if args.len() < 7 => {
                        return Err("Должны быть аргументы --numThreads и --seconds".to_string());
                    }
                    "primitives" | "students" | "philosophers" => {
                        run_type = Some(type_str.clone());
                    }
                    _ => {}
                }
                i += 2;
            }
            "--numThreads" => {
                let val: i64 = args[i + 1].parse().map_err(|e| format!("{}", e))?;
                if val <= 0 {
                    return Err("Количество потоков не может быть меньше 1".to_string());
                }
                num_threads = Some(val as usize);
                i += 2;
            }
            "--iterations" => {
                let val: i64 = args[i + 1].parse().map_err(|e| format!("{}", e))?;
                if val <= 0 {
                    return Err("Количество итераций не может быть меньше 1".to_string());
                }
                iterations = Some(val as usize);
                i += 2;
            }
            "--minCourse" => {
                let val: i32 = args[i + 1].parse().map_err(|e| format!("{}", e))?;
                if val < 0 {
                    return Err("Минимальный курс не может быть меньше 0".to_string());
                }
                min_course = Some(val);
                i += 2;
            }
            "--filename" => {
                let val = &args[i + 1];
                if val.is_empty() {
                    return Err("Имя файла не может быть пустым".to_string());
                }
                filename = Some(val.clone());
                i += 2;
            }
            "--seconds" => {
                let val: i64 = args[i + 1].parse().map_err(|e| format!("{}", e))?;
                if val < 1 {
                    return Err("Количество секунд не может быть меньше 1".to_string());
                }
                seconds = Some(val as u64);
                i += 2;
            }
            _ => i += 1,
        }
    }

    match run_type.as_deref() {
        Some("primitives") => {
            if let (Some(t), Some(iters)) = (num_threads, iterations) {
                primitives_benchmark(t, iters);
            }
            Ok(())
        }
        Some("students") => {
            if let (Some(file), Some(t), Some(course)) = (filename, num_threads, min_course) {
                let students = read_students(&file)?;
                students_benchmark(&students, t, course)?;
            }
            Ok(())
        }
        Some("philosophers") => {
            if let (Some(t), Some(secs)) = (num_threads, seconds) {
                philosophers_benchmark(t, secs)?;
            }
            Ok(())
        }
        _ => Err("Не указан --type (primitives, students или philosophers)".to_string()),
    }
}

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("Ошибка: {}", e);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
