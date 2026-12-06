use std::fs::File;
use std::io::{BufRead, BufReader};
use std::thread;
use std::time::Instant;

pub struct Student {
    pub fio: String,
    pub course: i32,
    pub debts: i32,
}

pub fn find_expelled(students: &[Student], min_course: i32) -> Vec<&str> {
    let mut out = Vec::new();
    for s in students {
        if s.course > min_course && s.debts > 3 {
            out.push(s.fio.as_str());
        }
    }
    out
}

pub fn find_expelled_parallel(
    students: &[Student],
    min_course: i32,
    num_threads: usize,
) -> Result<Vec<&str>, String> {
    if num_threads > students.len() {
        return Err("Количество потоков не может быть больше количества студентов".to_string());
    }

    let chunk = students.len() / num_threads;
    let frac = students.len() % num_threads;

    let temp_v: Vec<Vec<&str>> = thread::scope(|s| {
        let mut threads = Vec::with_capacity(num_threads);
        let mut start = 0;

        for i in 0..num_threads {
            let chunk_size = chunk + usize::from(i < frac);
            let end = start + chunk_size;
            let slice = &students[start..end];

            threads.push(s.spawn(move || {
                let mut local = Vec::new();
                for st in slice {
                    if st.course > min_course && st.debts > 3 {
                        local.push(st.fio.as_str());
                    }
                }
                local
            }));

            start = end;
        }

        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });

    let found: usize = temp_v.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(found);
    for v in temp_v {
        out.extend(v);
    }

    Ok(out)
}

pub fn read_students(filename: &str) -> Result<Vec<Student>, String> {
    let file =
        File::open(filename).map_err(|_| format!("Не удалось открыть файл: {}", filename))?;
    let reader = BufReader::new(file);
    let mut students = Vec::new();

    for line_res in reader.lines() {
        let line = line_res.map_err(|e| e.to_string())?;
        if line.is_empty() {
            continue;
        }

        let mut parts = line.splitn(3, ';');
        if let (Some(full_name), Some(course_str), Some(debts_str)) =
            (parts.next(), parts.next(), parts.next())
        {
            let course: i32 = course_str.trim().parse().map_err(|e| format!("{}", e))?;
            let debts: i32 = debts_str.trim().parse().map_err(|e| format!("{}", e))?;

            students.push(Student {
                fio: full_name.to_string(),
                course,
                debts,
            });
        }
    }

    Ok(students)
}

fn measure_students<'a, F>(name: &str, func: F) -> Result<(), String>
where
    F: FnOnce() -> Result<Vec<&'a str>, String>,
{
    let start = Instant::now();
    let students = func()?;
    let ms = start.elapsed().as_secs_f64() * 1000.0;

    println!("{:>12}: {:.5} ms | Результаты:", name, ms);
    for s in students {
        print!("{}; ", s);
    }
    println!();
    Ok(())
}

pub fn students_benchmark(
    students: &[Student],
    num_threads: usize,
    min_course: i32,
) -> Result<(), String> {
    measure_students("Non-Parallel", || Ok(find_expelled(students, min_course)))?;
    measure_students("Parallel", || {
        find_expelled_parallel(students, min_course, num_threads)
    })?;
    Ok(())
}
